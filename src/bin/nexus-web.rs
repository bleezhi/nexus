use axum::{
    response::Redirect,
    routing::get,
    Router,
};
use std::net::SocketAddr;
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("nexus=info,tower_http=info")
        .init();

    let app = Router::new()
        .route("/nexus", get(|| async {
            Redirect::permanent("/nexus/")
        }))
        .route_service(
            "/nexus/",
            ServeFile::new("/home/bleez/nexus/web/index.html"),
        )
        .nest_service(
            "/nexus/assets",
            ServeDir::new("/home/bleez/nexus/web/assets"),
        );

    let address = SocketAddr::from(([0, 0, 0, 0], 8322));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("failed to bind NEXUS website");

    info!("NEXUS website listening on {}", address);

    axum::serve(listener, app)
        .await
        .expect("NEXUS website server failed");
}
