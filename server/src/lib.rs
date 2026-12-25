pub mod features;

use axum::{Router, routing::get};
use sqlx::PgPool;

use features::accounts;

pub fn app(pool: PgPool) -> Router {
    let router = Router::new()
        .route("/health", get(health))
        .route("/api/version", get(version));

    accounts::register_routes(router).with_state(pool)
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
