use axum::{Router, extract::DefaultBodyLimit, routing::get};
use sqlx::PgPool;

use super::{create_garden, get_gardens};

const LARGEST_REQUEST: usize = 4 * 1024;

pub fn register_routes(router: Router<PgPool>) -> Router<PgPool> {
    router.route(
        "/api/gardens",
        get(get_gardens)
            .post(create_garden)
            .layer(DefaultBodyLimit::max(LARGEST_REQUEST)),
    )
}
