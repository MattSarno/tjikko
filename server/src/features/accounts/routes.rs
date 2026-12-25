use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;

use super::get_session::get_session;

pub fn register_routes(router: Router<PgPool>) -> Router<PgPool> {
    router
        .route("/api/session", get(get_session))
        .route("/api/sign-in-code", post(|| async { "stub" }))
}
