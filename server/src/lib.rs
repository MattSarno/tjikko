pub mod features;

use axum::{
    Extension, Router,
    middleware::{from_fn_with_state, map_response},
    routing::get,
};
use sqlx::PgPool;

use features::{
    accounts, csrf_protection::refuse_other_websites, gardens, request_limits::limit_requests,
    response_storage::never_store, sign_in_codes::SignInCodes, time::Clock,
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
    clock: Clock,
) -> Router {
    let router = Router::new().route("/api/version", get(version));

    let codes = SignInCodes::new(application_url.clone(), neon_url);
    let router =
        accounts::register_routes(router, pool.clone(), codes, visitor_address_header.clone());
    let router = gardens::register_routes(router);

    limit_requests(router, visitor_address_header)
        .route("/health", get(health))
        .layer(from_fn_with_state(application_url, refuse_other_websites))
        .layer(map_response(never_store))
        .layer(Extension(clock))
        .with_state(pool)
}

async fn health() -> &'static str {
    "ok"
}

async fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
