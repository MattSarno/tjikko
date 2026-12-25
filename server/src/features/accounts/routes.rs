use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

use super::{ask_for_code, get_session};
use crate::features::sign_in_codes::SignInCodes;

pub fn register_routes(router: Router<PgPool>, codes: SignInCodes) -> Router<PgPool> {
    router
        .route("/api/session", get(get_session))
        .route("/api/sign-in-code", post(ask_for_code).with_state(codes))
}
