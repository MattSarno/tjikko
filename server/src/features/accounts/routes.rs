use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

use super::{SignInLimits, ask_for_code, get_session, sign_in, sign_out};
use crate::features::sign_in_codes::SignInCodes;

const SESSION_PATH: &str = "/api/session";

pub fn register_routes(
    router: Router<PgPool>,
    pool: PgPool,
    codes: SignInCodes,
    visitor_address_header: Option<String>,
) -> Router<PgPool> {
    let limits = SignInLimits::new(pool.clone(), visitor_address_header);

    router
        .route(SESSION_PATH, get(get_session).delete(sign_out))
        .route(
            SESSION_PATH,
            post(sign_in).with_state((pool.clone(), limits.clone(), codes.clone())),
        )
        .route(
            "/api/sign-in-codes",
            post(ask_for_code).with_state((pool, limits, codes)),
        )
}
