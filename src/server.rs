use axum::{extract::DefaultBodyLimit, http::StatusCode, routing::post, Json, Router};
use nexa_runtime::{compiler::Instruction, Vm};
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub fn serve(code: Vec<Instruction>, workers: usize, port: u16) -> Result<(), String> {
    let vm = Arc::new(Mutex::new(Vm::new(workers).map_err(|e| e.to_string())?));
    let code = Arc::new(code);
    let app = Router::new()
        .route(
            "/run",
            post(move |Json(data): Json<Value>| {
                let vm = vm.clone();
                let code = code.clone();
                async move {
                    tokio::task::spawn_blocking(move || {
                        let mut vm = vm.try_lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
                        let lines = vm
                            .run_input(&code, &data.to_string())
                            .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
                        Ok::<_, StatusCode>(Json(lines.to_vec()))
                    })
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                }
            }),
        )
        .layer(DefaultBodyLimit::max(65536));
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(4)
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
