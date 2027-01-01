mod socket;
use axum::{
    extract::DefaultBodyLimit,
    http::{Method, StatusCode, Uri},
    routing::{get, on, post, MethodFilter},
    Json, Router,
};
use nexa_runtime::{compiler::Instruction, vm::PreparedProgram, Vm};
use serde_json::Value;
use std::sync::{Arc, Mutex};

type Pool = Arc<Mutex<Vec<Vm>>>;

async fn execute(
    pool: Pool,
    code: Arc<PreparedProgram>,
    data: Value,
) -> Result<Vec<String>, StatusCode> {
    let mut vm = pool
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .pop()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    tokio::task::spawn_blocking(move || {
        let result = vm
            .run_json(&code, data)
            .map(|lines| lines.to_vec())
            .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY);
        pool.lock()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .push(vm);
        result
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
}

fn response(lines: Vec<String>) -> Result<(StatusCode, Json<Value>), StatusCode> {
    let [line] = lines.as_slice() else {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    };
    let mut reply: Value =
        serde_json::from_str(line).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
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

pub fn serve(
    code: Vec<Instruction>,
    workers: usize,
    port: u16,
    instances: usize,
) -> Result<(), String> {
    if !(1..=32).contains(&instances) || !(1..=256 / instances).contains(&workers) {
        return Err("expected 1-32 instances and at most 256 workers total".into());
    }
    let mut available = Vec::with_capacity(instances);
    for _ in 0..instances {
        available.push(Vm::new(workers).map_err(|e| e.to_string())?);
    }
    let pool = Arc::new(Mutex::new(available));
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
                let free = health
                    .lock()
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                    .len();
                Ok::<_, StatusCode>(Json(
                    serde_json::json!({"instances":instances,"available":free}),
                ))
            }),
        )
        .route("/run", post(move |Json(data): Json<Value>| {
            let request = execute(pool.clone(), code.clone(), data);
            async move { request.await.map(Json) }
        }))
        .route("/api/{*path}", on(methods, move |method: Method, uri: Uri, body: axum::body::Bytes| {
            let pool = rest_pool.clone();
            let code = rest_code.clone();
            async move {
                let body: Value = if body.is_empty() { Value::Null } else {
                    serde_json::from_slice(&body).map_err(|_|StatusCode::BAD_REQUEST)?
                };
                let mut data = serde_json::json!({"method":method.as_str(),"path":uri.path(),"query":uri.query().unwrap_or("")});
                data["body"]=body;
                response(execute(pool, code, data).await?)
            }
        }))
        .layer(DefaultBodyLimit::max(65536)).layer(axum::middleware::from_fn(request_metadata));
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(instances)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?
        .block_on(async {
            let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
            eprintln!("POST http://{}/run", listener.local_addr()?);
            axum::serve(listener, app).await
        })
        .map_err(|e: std::io::Error| e.to_string())
}
