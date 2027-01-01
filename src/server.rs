mod admission;
mod socket;
pub use admission::Limits;
use admission::{Lease, Scheduler};
use axum::extract::{FromRequest, Request};
use axum::{
    http::{Method, StatusCode, Uri},
    routing::{get, on, post, MethodFilter},
    Json, Router,
};
use nexa_runtime::{compiler::Instruction, vm::PreparedProgram, Vm};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tokio::time::{timeout, Duration};

type Pool = Arc<Scheduler>;

async fn execute(
    mut lease: Lease,
    code: Arc<PreparedProgram>,
    data: Value,
    routed: bool,
) -> Result<Value, StatusCode> {
    tokio::task::spawn_blocking(move || {
        let vm = lease.vm();
        if routed {
            vm.run_json_reply(&code, data)
        } else {
            vm.run_json(&code, data)
                .map(|lines| serde_json::json!(lines))
        }
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
}
fn response(mut reply: Value) -> Result<(StatusCode, Json<Value>), StatusCode> {
    let status = reply["status"]
        .as_u64()
        .filter(|v| (200..=599).contains(v))
        .and_then(|v| StatusCode::from_u16(v as u16).ok())
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let body = reply
        .get_mut("body")
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?
        .take();
    Ok((status, Json(body)))
}

async fn buffer(
    request: Request,
    pool: &Pool,
) -> Result<(axum::http::request::Parts, axum::body::Bytes, Lease), StatusCode> {
    use axum::body::HttpBody;
    let (parts, body) = request.into_parts();
    // Reserve the full limit for unknown-length (chunked) uploads.
    let length = body.size_hint().upper().unwrap_or(65536);
    let budget = pool.budget(length)?;
    let bytes = timeout(
        Duration::from_secs(10),
        axum::body::to_bytes(body, length as usize),
    )
    .await
    .map_err(|_| StatusCode::REQUEST_TIMEOUT)?
    .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let lease = pool.reserve(budget).await?;
    Ok((parts, bytes, lease))
}

pub fn serve(
    code: Vec<Instruction>,
    workers: usize,
    port: u16,
    instances: usize,
    limits: Limits,
) -> Result<(), String> {
    if !(1..=32).contains(&instances) || !(1..=256 / instances).contains(&workers) {
        return Err("expected 1-32 instances and at most 256 workers total".into());
    }
    let mut available = Vec::with_capacity(instances);
    for _ in 0..instances {
        available.push(Vm::new(workers).map_err(|e| e.to_string())?);
    }
    let pool = Scheduler::new(available, limits);
    let stats = pool.clone();
    let connections = pool.connections.clone();
    let health = pool.clone();
    let code = Arc::new(PreparedProgram::new(code)?);
    let rest_pool = pool.clone();
    let rest_code = code.clone();
    let methods = MethodFilter::GET
        .or(MethodFilter::POST)
        .or(MethodFilter::PUT)
        .or(MethodFilter::PATCH)
        .or(MethodFilter::DELETE);
    async fn request_metadata(
        req: axum::extract::Request,
        next: axum::middleware::Next,
    ) -> axum::response::Response {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut response = next.run(req).await;
        response
            .headers_mut()
            .insert("x-nexa-request-id", id.into());
        if response.status() == StatusCode::SERVICE_UNAVAILABLE {
            response
                .headers_mut()
                .insert("retry-after", axum::http::HeaderValue::from_static("1"));
        }
        response.headers_mut().insert(
            "cache-control",
            axum::http::HeaderValue::from_static("no-store"),
        );
        response
    }
    let socket_pool = pool.clone();
    let socket_code = code.clone();
    let ws = get(move |req: axum::extract::Request| {
        socket::upgrade(req, socket_pool.clone(), socket_code.clone())
    });
    let app = Router::new()
        .route("/ws",ws.clone())
        .route("/ws/api/{*path}",ws)
        .route(
            "/",
            get(|| async { axum::response::Html(include_str!("playground.html")) }),
        )
        .route(
            "/health",
            get(move || async move {
                let free = health.idle
                    .lock()
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                    .len();
                Ok::<_, StatusCode>(Json(
                    serde_json::json!({"instances":instances,"available":free}),
                ))
            }),
        )
        .route("/health/load",get(move || {let report=stats.stats();async move {Json(report)}}))
        .route("/run", post(move |request:Request| {
            let pool=pool.clone();
            let code=code.clone();
            async move {
                let (parts,body,lease)=buffer(request,&pool).await?;
                let Json(data)=Json::<Value>::from_request(Request::from_parts(parts,body.into()),&()).await.map_err(|e|e.status())?;
                execute(lease,code,data,false).await.map(Json)
            }
        }))
        .route("/api/{*path}", on(methods, move |method: Method, uri: Uri, request:Request| {
            let pool=rest_pool.clone();
            let code=rest_code.clone();
            async move {
                let (_,body,lease)=buffer(request,&pool).await?;
                let body:Value=if body.is_empty(){Value::Null}else{
                    serde_json::from_slice(&body).map_err(|_|StatusCode::BAD_REQUEST)?
                };
                let mut data=serde_json::json!({"method":method.as_str(),"path":uri.path(),"query":uri.query().unwrap_or("")});
                data["body"]=body;
                response(execute(lease,code,data,true).await?)
            }
        }))
        .layer(axum::middleware::from_fn(request_metadata));
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(instances)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?
        .block_on(async {
            let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
            eprintln!("POST http://{}/run", listener.local_addr()?);
            use hyper_util::{
                rt::{TokioIo, TokioTimer},
                service::TowerToHyperService,
            };
            loop {
                let (stream, _) = match listener.accept().await {
                    Ok(pair) => pair,
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::Interrupted | std::io::ErrorKind::ConnectionAborted
                        ) =>
                    {
                        continue
                    }
                    Err(e) => {
                        eprintln!("accept failed: {e}");
                        tokio::time::sleep(Duration::from_millis(200)).await;
                        continue;
                    }
                };
                let _ = stream.set_nodelay(true);
                // Pause accepting when full. No task or HTTP buffers are
                // allocated for connections waiting in the OS backlog.
                let Ok(permit) = connections.clone().acquire_owned().await else {
                    break;
                };
                let service = TowerToHyperService::new(app.clone());
                tokio::spawn(async move {
                    let _permit = permit;
                    let _ = hyper::server::conn::http1::Builder::new()
                        .timer(TokioTimer::new())
                        .header_read_timeout(Duration::from_secs(15))
                        .max_buf_size(16384)
                        .serve_connection(TokioIo::new(stream), service)
                        .with_upgrades()
                        .await;
                });
            }
            Ok::<(), std::io::Error>(())
        })
        .map_err(|e: std::io::Error| e.to_string())
}
