use axum::{
    extract::DefaultBodyLimit,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use nexa_runtime::{compiler::Instruction, Vm};
use serde_json::Value;
use std::sync::{Arc, Mutex};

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
    let code = Arc::new(code);
    let app = Router::new()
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
        .route(
            "/run",
            post(move |Json(data): Json<Value>| {
                let pool = pool.clone();
                let code = code.clone();
                async move {
                    let mut vm = pool
                        .lock()
                        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                        .pop()
                        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
                    tokio::task::spawn_blocking(move || {
                        let result = vm
                            .run_input(&code, &data.to_string())
                            .map(|lines| Json(lines.to_vec()))
                            .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY);
                        pool.lock()
                            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                            .push(vm);
                        result
                    })
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                }
            }),
        )
        .layer(DefaultBodyLimit::max(65536));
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
