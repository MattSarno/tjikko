use axum::{Router, extract::DefaultBodyLimit, routing::post};
use sqlx::PgPool;

use super::create_garden;

const LARGEST_REQUEST: usize = 4 * 1024;

pub fn register_routes(router: Router<PgPool>) -> Router<PgPool> {
    router.route(
        "/api/gardens",
        post(create_garden).layer(DefaultBodyLimit::max(LARGEST_REQUEST)),
    )
}
