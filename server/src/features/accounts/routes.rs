use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

use super::{ask_for_code, get_session, sign_in};
use crate::features::sign_in_codes::SignInCodes;

pub fn register_routes(router: Router<PgPool>, pool: PgPool, codes: SignInCodes) -> Router<PgPool> {
    router
        .route("/api/session", get(get_session))
        .route(
            "/api/session",
            post(sign_in).with_state((pool, codes.clone())),
        )
        .route("/api/sign-in-codes", post(ask_for_code).with_state(codes))
}
