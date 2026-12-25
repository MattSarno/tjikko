pub mod features;

use axum::{Router, routing::get};
use sqlx::PgPool;

use features::accounts::get_session;

pub fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/version", get(version))
        .route("/api/session", get(get_session))
        .with_state(pool)
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
