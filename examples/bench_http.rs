//! Loopback-only comparison service for benchmarks/http/run.py.
use axum::{
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};

async fn invoice(Json(lines): Json<Vec<[i64; 3]>>) -> Json<[i64; 2]> {
    let mut total = 0;
    let mut missing = 0;
    for [price, qty, stock] in lines {
        let cost = price * qty;
        total += cost + cost * 11 / 100;
        missing += (qty - stock).max(0);
    }
    Json([total, missing])
}

async fn predict(Json(rows): Json<Vec<[i64; 3]>>) -> Json<Vec<[i64; 3]>> {
    Json(
        rows.into_iter()
            .map(|[a, b, c]| {
                [
                    (2 * a + b - c + 1).max(0),
                    (-a + 2 * b + c - 2).max(0),
                    (3 * a - 2 * b + c).max(0),
                ]
            })
            .collect(),
    )
}

fn main() -> std::io::Result<()> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?
        .block_on(async {
            let app = Router::new()
                .route("/api/health", get(|| async { Json(json!({"ready":true})) }))
                .route("/api/echo", post(|data: Json<Value>| async { data }))
                .route("/api/invoice", post(invoice))
                .route("/api/predict", post(predict));
            let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await?;
            eprintln!("PORT {}", listener.local_addr()?.port());
            axum::serve(listener, app).await
        })
}
