use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{delete, get},
};
use sqlx::PgPool;

use super::{delete_garden, get_gardens, save_garden};

const LARGEST_REQUEST: usize = 4 * 1024;

pub fn register_routes(router: Router<PgPool>) -> Router<PgPool> {
    router
        .route(
            "/api/gardens",
            get(get_gardens)
                .post(save_garden)
                .layer(DefaultBodyLimit::max(LARGEST_REQUEST)),
        )
        .route("/api/gardens/{id}", delete(delete_garden))
}
