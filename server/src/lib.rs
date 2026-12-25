pub mod features;

use axum::{Router, routing::get};
use sqlx::PgPool;

pub fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/version", get(version))
        .route("/api/session", get(session))
        .with_state(pool)
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// Stub: wrong on purpose, so the tests compile and fail.
async fn session() -> &'static str {
    "stub"
}
