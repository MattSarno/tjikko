use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

use super::{ask_for_code, get_session, sign_in, sign_out};
use crate::features::sign_in_codes::SignInCodes;

const SESSION_PATH: &str = "/api/session";

pub fn register_routes(router: Router<PgPool>, pool: PgPool, codes: SignInCodes) -> Router<PgPool> {
    router
        .route(SESSION_PATH, get(get_session).delete(sign_out))
        .route(
            SESSION_PATH,
            post(sign_in).with_state((pool, codes.clone())),
        )
        .route("/api/sign-in-codes", post(ask_for_code).with_state(codes))
}
