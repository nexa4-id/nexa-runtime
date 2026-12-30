//! Host HTTP transport. Nexa scripts never inherit network access.
use axum::{
    body::Bytes,
    http::{Request, Uri},
};
use http_body_util::{BodyExt, Full, Limited};
use hyper_util::{client::legacy::Client, rt::TokioExecutor};
use serde_json::{json, Value};
use std::time::Duration;

pub async fn request(url: &str, body: Option<&str>) -> Result<Value, String> {
    let uri = url.parse::<Uri>().map_err(|_| "invalid URL")?;
    if !matches!(uri.scheme_str(), Some("http" | "https"))
        || uri.authority().is_none_or(|a| a.as_str().contains('@'))
        || url.contains('#')
    {
        return Err("expected an HTTP(S) URL without credentials or fragment".into());
    }
    let mut builder = Request::builder().uri(uri);
    if let Some(data) = body {
        if data.len() > 1048576 {
            return Err("JSON body too large".into());
        }
        serde_json::from_str::<Value>(data).map_err(|e| e.to_string())?;
        builder = builder
            .method("POST")
            .header("content-type", "application/json");
    }
    let req = builder
        .body(Full::new(Bytes::copy_from_slice(
            body.unwrap_or_default().as_bytes(),
        )))
        .map_err(|e| e.to_string())?;
    // Keep the ring provider on builds without the AWS-LC toolchain.
    // rustls 0.23.48 deprecated it for lack of post-quantum algorithms.
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let transport = hyper_rustls::HttpsConnectorBuilder::new()
        .with_provider_and_webpki_roots(provider)
        .map_err(|e| e.to_string())?
        .https_or_http()
        .enable_http1()
        .build();
    let client = Client::builder(TokioExecutor::new()).build(transport);
    tokio::time::timeout(Duration::from_secs(15), async {
        let response = client.request(req).await.map_err(|e| e.to_string())?;
        let status = response.status().as_u16();
        let bytes = Limited::new(response.into_body(), 4 * 1024 * 1024)
            .collect()
            .await
            .map_err(|e| e.to_string())?
            .to_bytes();
        let text = std::str::from_utf8(&bytes).map_err(|_| "response is not UTF-8")?;
        Ok(json!({"status":status,"body":text}))
    })
    .await
    .map_err(|_| "HTTP timeout")?
}
