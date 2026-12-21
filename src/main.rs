use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tracing::info;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    name: &'static str,
    version: &'static str,
    node: &'static str,
    role: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "online",
        name: "NEXUS",
        version: env!("CARGO_PKG_VERSION"),
        node: "bleez.uber.space",
        role: "genesis",
    })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("nexus=info,tower_http=info")
        .init();

    let app = Router::new()
        .route("/nexus/v1/health", get(health))
        .layer(CorsLayer::permissive());

    let address = SocketAddr::from(([0, 0, 0, 0], 8321));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("failed to bind NEXUS API");

    info!("NEXUS API listening on {}", address);

    axum::serve(listener, app)
        .await
        .expect("NEXUS API server failed");
}
