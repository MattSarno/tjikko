pub mod features;

use axum::{Router, routing::get};

/// Builds the application router.
pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/version", get(version))
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
