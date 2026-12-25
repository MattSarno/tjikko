pub mod features;

use axum::{Router, routing::get};
use sqlx::PgPool;

use features::{accounts, sign_in_codes::SignInCodes};

#[expect(
    clippy::disallowed_methods,
    reason = "this is where features register their routes"
)]
pub fn app(pool: PgPool, neon_url: String) -> Router {
    let router = Router::new()
        .route("/health", get(health))
        .route("/api/version", get(version));

    let codes = SignInCodes::new(neon_url);
    accounts::register_routes(router, codes).with_state(pool)
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
