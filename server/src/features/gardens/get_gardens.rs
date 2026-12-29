use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{garden::Garden, load_gardens::load_gardens};
use crate::features::accounts::CurrentUser;

pub async fn get_gardens(
    CurrentUser(user): CurrentUser,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Garden>>, StatusCode> {
    let gardens = load_gardens(&pool, user.id).await.map_err(|error| {
        eprintln!("Could not load someone's gardens.\n{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(gardens))
}
