use axum::{routing::get, Json, Router};
use std::env;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("127.0.0.1:{port}");

    let app = Router::new()
        .route("/", get(handle_home))
        .route("/health", get(handle_health));

    let listener = TcpListener::bind(&addr).await.expect("Failed to bind to address");
    println!("Server listening on http://{addr}");
    axum::serve(listener, app).await.expect("Server error");
}

async fn handle_home() -> &'static str {
    "Hello, World!\n"
}

async fn handle_health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}
