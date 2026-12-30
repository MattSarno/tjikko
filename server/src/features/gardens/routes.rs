use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{delete, get},
};
use sqlx::PgPool;

use super::{add_season, delete_garden, get_gardens, get_seasons, save_garden};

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
        .route(
            "/api/gardens/{id}/seasons",
            get(get_seasons)
                .post(add_season)
                .layer(DefaultBodyLimit::max(LARGEST_REQUEST)),
        )
}
