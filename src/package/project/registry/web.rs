use super::*;
use axum::{
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::Html,
    routing::{get, post},
    Json, Router,
};
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
};

const PAGE: &str = include_str!("../../../../catalog/dist/index.html");
pub(super) fn url() -> Result<String, String> {
    let base = env::var("NEXA_REGISTRY").unwrap_or_else(|_| "http://127.0.0.1:7878".into());
    let base = base.trim_end_matches('/');
    if !base.is_ascii() || base.contains(['@', '?', '#', '\\']) || base.bytes().any(|b| b <= 32) {
        return Err("invalid registry URL".into());
    }
    if let Some(host) = base.strip_prefix("https://") {
        if !host.is_empty() && !host.starts_with('/') {
            return Ok(base.into());
        }
    }
    if base
        .strip_prefix("http://127.0.0.1:")
        .is_some_and(|p| p.parse::<u16>().is_ok())
    {
        return Ok(base.into());
    }
    Err("use HTTPS or http://127.0.0.1:PORT".into())
}
fn token() -> Result<String, String> {
    let t = env::var("NEXA_TOKEN").map_err(|_| "set NEXA_TOKEN for publishing")?;
    if t.len() < 24 || !t.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(
            "NEXA_TOKEN must contain at least 24 printable non-space ASCII characters".into(),
        );
    }
    Ok(t)
}
fn request(base: &str, body: Option<&Release>) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.env_remove("NEXA_TOKEN").args([
        "-q",
        "--silent",
        "--show-error",
        "--globoff",
        "--max-time",
        "30",
        "--max-filesize",
        "4194304",
        "--write-out",
        "%{http_code}",
    ]);
    if base.starts_with("http://127.0.0.1:") {
        cmd.args(["--noproxy", "127.0.0.1"]);
    }
    let mut payload = None;
    let mut header = None;
    if let Some(r) = body {
        let mut f = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
        serde_json::to_writer(f.as_file_mut(), r).map_err(|e| e.to_string())?;
        cmd.args([
            "-H",
            "Content-Type: application/json",
            "-H",
            "@-",
            "--data-binary",
        ])
        .arg(format!("@{}", f.path().display()))
        .arg(format!("{base}/v1/packages"))
        .stdin(Stdio::piped());
        payload = Some(f);
        header = Some(format!("Authorization: Bearer {}\n", token()?));
    } else {
        cmd.arg(format!("{base}/index.json"));
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl: {e}"))?;
    if let Some(h) = header {
        child
            .stdin
            .take()
            .ok_or("missing stdin")?
            .write_all(h.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let result = child.wait_with_output().map_err(|e| e.to_string())?;
    drop(payload);
    if !result.status.success() {
        return Err(format!(
            "registry request failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    let mut buf = result.stdout;
    if buf.len() < 3 {
        return Err("missing HTTP status".into());
    }
    let status = buf.split_off(buf.len() - 3);
    if !matches!(status.as_slice(), b"200" | b"201") {
        return Err(format!(
            "registry HTTP {}: {}",
            String::from_utf8_lossy(&status),
            String::from_utf8_lossy(&buf)
                .chars()
                .take(250)
                .collect::<String>()
        ));
    }
    Ok(buf)
}
pub(super) fn fetch(base: &str) -> Result<Catalog, String> {
    serde_json::from_slice(&request(base, None)?).map_err(|e| format!("registry index: {e}"))
}
pub(super) fn upload(base: &str, r: &Release) -> Result<(), String> {
    let reply = request(base, Some(r))?;
    if reply != r.digest().as_bytes() {
        return Err("unexpected publish receipt".into());
    }
    Ok(())
}
enum Publishers {
    ReadOnly,
    Single(String),
    Scoped(std::collections::BTreeMap<String, String>),
}
fn fingerprint(token: &str) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let mut digest = String::with_capacity(64);
    for b in Sha256::digest(token.as_bytes()) {
        write!(&mut digest, "{b:02x}").unwrap();
    }
    digest
}
impl Publishers {
    fn load() -> Result<Self, String> {
        match (env::var_os("NEXA_PUBLISHERS"), env::var_os("NEXA_TOKEN")) {
            (None, None) => Ok(Self::ReadOnly),
            (None, Some(_)) => Ok(Self::Single(fingerprint(&token()?))),
            (Some(_), Some(_)) => Err("choose NEXA_PUBLISHERS or NEXA_TOKEN, not both".into()),
            (Some(path), None) => {
                let scopes: std::collections::BTreeMap<String, String> =
                    read(&PathBuf::from(path))?;
                for (name, key) in &scopes {
                    valid_name(name)?;
                    if key.len() != 64
                        || !key
                            .bytes()
                            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
                    {
                        return Err("expected lowercase SHA-256 publisher fingerprints".into());
                    }
                }
                Ok(Self::Scoped(scopes))
            }
        }
    }
    fn allows(&self, name: &str, headers: &HeaderMap) -> bool {
        let Some(secret) = headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
        else {
            return false;
        };
        if secret.len() < 24 || !secret.bytes().all(|c| c.is_ascii_graphic()) {
            return false;
        }
        let digest = fingerprint(secret);
        match self {
            Self::ReadOnly => false,
            Self::Single(key) => key == &digest,
            Self::Scoped(keys) => keys.get(name) == Some(&digest),
        }
    }
}
struct Store {
    file: PathBuf,
    items: Mutex<Catalog>,
    publishers: Publishers,
}
async fn publish(
    State(s): State<Arc<Store>>,
    headers: HeaderMap,
    Json(r): Json<Release>,
) -> Result<(StatusCode, String), (StatusCode, String)> {
    if matches!(s.publishers, Publishers::ReadOnly) {
        return Err((StatusCode::FORBIDDEN, "read only".into()));
    }
    if !s.publishers.allows(&r.name, &headers) {
        return Err((StatusCode::UNAUTHORIZED, "invalid token".into()));
    }
    let mut items = s
        .items
        .lock()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "lock failed".into()))?;
    if items
        .iter()
        .any(|p| p.name == r.name && p.version == r.version)
    {
        return Err((StatusCode::CONFLICT, "version already exists".into()));
    }
    let receipt = r.digest();
    let mut next = items.clone();
    accept(&mut next, r).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    if serde_json::to_vec_pretty(&next)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .len()
        + 1
        > 4194304
    {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "registry index capacity reached".into(),
        ));
    }
    save(&s.file, &next).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    *items = next;
    Ok((StatusCode::CREATED, receipt))
}
pub(in crate::package) fn serve(args: &[String]) -> Result<String, String> {
    if args.len() > 2 {
        return Err("registry DIR [PORT]".into());
    }
    let dir = PathBuf::from(args.first().ok_or("registry DIR [PORT]")?);
    let port = args
        .get(1)
        .map_or(Ok(7878), |p| p.parse::<u16>())
        .map_err(|_| "invalid port")?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join("index.json");
    let items: Catalog = if file.exists() { read(&file)? } else { vec![] };
    let publishers = Publishers::load()?;
    let store = Arc::new(Store {
        file,
        items: Mutex::new(items),
        publishers,
    });
    let app =
        Router::new()
            .route("/", get(|| async { Html(PAGE) }))
            .route("/index.html", get(|| async { Html(PAGE) }))
            .route(
                "/learn.html",
                get(|| async { Html(include_str!("../../../../catalog/dist/learn.html")) }),
            )
            .route(
                "/reference.html",
                get(|| async { Html(include_str!("../../../../catalog/dist/reference.html")) }),
            )
            .route(
                "/functions.json",
                get(|| async {
                    let mut items = crate::standard_functions().to_vec();
                    items.sort_unstable();
                    Json(
                        items
                            .into_iter()
                            .map(|(name, arity)| serde_json::json!({"name":name,"arity":arity}))
                            .collect::<Vec<_>>(),
                    )
                }),
            )
            .route(
                "/v1/packages/{name}/{version}/api",
                get(
                    |State(s): State<Arc<Store>>,
                     axum::extract::Path((name, version)): axum::extract::Path<(
                        String,
                        String,
                    )>| async move {
                        let items = s
                            .items
                            .lock()
                            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                        items
                            .iter()
                            .find(|p| p.name == name && p.version == version)
                            .map(|p| Json(p.api.clone()))
                            .ok_or(StatusCode::NOT_FOUND)
                    },
                ),
            )
            .route(
                "/index.json",
                get(|State(s): State<Arc<Store>>| async move {
                    s.items
                        .lock()
                        .map(|items| Json(items.clone()))
                        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
                }),
            )
            .route("/v1/packages", post(publish))
            .layer(DefaultBodyLimit::max(512 * 1024))
            .with_state(store);
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?
        .block_on(async {
            let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
            eprintln!("http://{}", listener.local_addr()?);
            axum::serve(listener, app).await
        })
        .map_err(|e: std::io::Error| e.to_string())?;
    Ok(String::new())
}
