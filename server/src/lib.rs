pub mod features;

use axum::{
    Router,
    middleware::{from_fn_with_state, map_response},
    routing::get,
};
use sqlx::PgPool;

use features::{
    accounts, csrf_protection::refuse_other_websites, response_storage::never_store,
    sign_in_codes::SignInCodes,
};

pub const LISTENING_ON: &str = "Listening on ";

#[expect(
    clippy::disallowed_methods,
    reason = "this is where features register their routes"
)]
pub fn app(
    pool: PgPool,
    application_url: String,
    neon_url: String,
    visitor_address_header: Option<String>,
) -> Router {
    let router = Router::new()
        .route("/health", get(health))
        .route("/api/version", get(version));

    let codes = SignInCodes::new(application_url.clone(), neon_url);
    accounts::register_routes(router, pool.clone(), codes, visitor_address_header)
        .layer(from_fn_with_state(application_url, refuse_other_websites))
        .layer(map_response(never_store))
        .with_state(pool)
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
