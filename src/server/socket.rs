//! Local WebSocket transport. One JSON request at a time per upgraded stream.
use super::*;
use axum::{
    extract::Request,
    response::{IntoResponse, Response},
};
use base64::prelude::*;
use hyper_util::rt::TokioIo;
use sha1::{Digest, Sha1};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    time::{timeout, Duration},
};
type Stream = TokioIo<hyper::upgrade::Upgraded>;
const LIMIT: usize = 65536;

pub(super) async fn upgrade(
    mut req: Request,
    pool: Pool,
    code: Arc<PreparedProgram>,
) -> Result<Response, StatusCode> {
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(64);
    let path = req
        .uri()
        .path()
        .strip_prefix("/ws")
        .ok_or(StatusCode::BAD_REQUEST)?
        .to_owned();
    let headers = req.headers();
    if headers.contains_key("origin") {
        return Err(StatusCode::FORBIDDEN);
    }
    let header = |key: &str| headers.get(key).and_then(|x| x.to_str().ok()).unwrap_or("");
    let key = header("sec-websocket-key");
    if req.method() != Method::GET
        || req.version() != hyper::Version::HTTP_11
        || !header("connection")
            .split(',')
            .any(|s| s.trim().eq_ignore_ascii_case("upgrade"))
        || !header("upgrade").eq_ignore_ascii_case("websocket")
        || header("sec-websocket-version") != "13"
        || key.len() != 24
        || BASE64_STANDARD.decode(key).map_or(true, |b| b.len() != 16)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let permit = SLOTS
        .try_acquire()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let accept = BASE64_STANDARD.encode(Sha1::digest(format!(
        "{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
    )));
    let upgraded = hyper::upgrade::on(&mut req);
    tokio::spawn(async move {
        let _permit = permit;
        if let Ok(Ok(io)) = timeout(Duration::from_secs(5), upgraded).await {
            let mut io = TokioIo::new(io);
            let mut partial = None;
            while let Ok(Ok(true)) = timeout(
                Duration::from_secs(30),
                step(&mut io, &mut partial, &pool, &code, &path),
            )
            .await
            {}
        }
    });
    Ok((
        StatusCode::SWITCHING_PROTOCOLS,
        [
            ("upgrade", "websocket"),
            ("connection", "Upgrade"),
            ("sec-websocket-accept", &accept),
        ],
        (),
    )
        .into_response())
}
async fn send(io: &mut Stream, op: u8, data: &[u8]) -> std::io::Result<bool> {
    io.write_u8(128 | op).await?;
    match data.len() {
        0..=125 => io.write_u8(data.len() as u8).await?,
        126..=65535 => {
            io.write_u8(126).await?;
            io.write_u16(data.len() as u16).await?;
        }
        n => {
            io.write_u8(127).await?;
            io.write_u64(n as u64).await?;
        }
    }
    io.write_all(data).await?;
    Ok(op != 8)
}
async fn close(io: &mut Stream, status: u16) -> std::io::Result<bool> {
    send(io, 8, &status.to_be_bytes()).await
}
async fn step(
    io: &mut Stream,
    partial: &mut Option<Vec<u8>>,
    pool: &Pool,
    code: &Arc<PreparedProgram>,
    path: &str,
) -> std::io::Result<bool> {
    let first = io.read_u8().await?;
    let last = first & 128 != 0;
    let op = first & 15;
    let second = io.read_u8().await?;
    let len = second & 127;
    if first & 112 != 0 || second & 128 == 0 || (op >= 8 && (!last || len > 125)) {
        return close(io, 1002).await;
    }
    let size = match len {
        126 => {
            let n = io.read_u16().await?;
            if n < 126 {
                return close(io, 1002).await;
            }
            n as u64
        }
        127 => {
            let n = io.read_u64().await?;
            if !(65536..=i64::MAX as u64).contains(&n) {
                return close(io, 1002).await;
            }
            n
        }
        n => n as u64,
    };
    if size > LIMIT as u64 {
        return close(io, 1009).await;
    }
    let mut mask = [0; 4];
    io.read_exact(&mut mask).await?;
    let mut data = vec![0; size as usize];
    io.read_exact(&mut data).await?;
    for (i, b) in data.iter_mut().enumerate() {
        *b ^= mask[i % 4];
    }
    match op {
        8 => {
            if data.len() == 1 {
                return close(io, 1002).await;
            }
            if data.len() >= 2 {
                if !matches!(u16::from_be_bytes([data[0],data[1]]),1000..=1003|1007..=1014|3000..=4999)
                {
                    return close(io, 1002).await;
                }
                if std::str::from_utf8(&data[2..]).is_err() {
                    return close(io, 1007).await;
                }
            }
            return send(io, 8, &data).await;
        }
        9 => return send(io, 10, &data).await,
        10 => return Ok(true),
        2 => return close(io, 1003).await,
        1 if partial.is_none() => {}
        0 if partial.is_some() => {
            let mut bytes = partial.take().unwrap();
            if bytes.len() + data.len() > LIMIT {
                return close(io, 1009).await;
            }
            bytes.extend(data);
            data = bytes;
        }
        _ => return close(io, 1002).await,
    }
    if !last {
        *partial = Some(data);
        return Ok(true);
    }
    if std::str::from_utf8(&data).is_err() {
        return close(io, 1007).await;
    }
    let result = async {
        let lease = pool.reserve(pool.budget(data.len() as u64)?).await?;
        let input: Value = serde_json::from_slice(&data).map_err(|_| StatusCode::BAD_REQUEST)?;
        let routed = if path.is_empty() {
            input
        } else {
            let mut request = serde_json::json!({"method":"POST","path":path,"query":""});
            request["body"] = input;
            request
        };
        let lines = execute(lease, code.clone(), routed, !path.is_empty()).await?;
        if path.is_empty() {
            Ok::<_, StatusCode>((StatusCode::OK, Json(lines)))
        } else {
            response(lines)
        }
    }
    .await;
    let reply = match result {
        Ok((status, Json(body))) => serde_json::json!({"status":status.as_u16(),"output":body}),
        Err(status) => serde_json::json!({"status":status.as_u16()}),
    }
    .to_string();
    if reply.len() > 1048576 {
        return close(io, 1009).await;
    }
    send(io, 1, reply.as_bytes()).await
}
