use axum::{Router, routing::get};
use sqlx::PgPool;

use super::get_session::get_session;

pub fn register_routes(router: Router<PgPool>) -> Router<PgPool> {
    router.route("/api/session", get(get_session))
}
