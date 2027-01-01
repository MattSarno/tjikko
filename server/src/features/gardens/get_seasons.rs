use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};

use super::{
    garden::{can_add_season, next_season},
    garden_error::GardenError,
    growing_season::GrowingSeason,
    seasons::{Season, load_seasons},
};
use crate::features::{
    accounts::CurrentUser,
    time::{Date, Today},
};

#[derive(Serialize)]
pub struct SeasonsResponse {
    seasons: Vec<Season>,
    next: Option<Season>,
    today: Date,
}

impl SeasonsResponse {
    pub fn new(growing_season: &GrowingSeason, seasons: Vec<Season>, today: Date) -> Self {
        let next = next_season(growing_season, &seasons, today);
        let next = can_add_season(&next, growing_season, &seasons, today).then_some(next);

        Self {
            seasons,
            next,
            today,
        }
    }
}

pub async fn get_seasons(
    CurrentUser(user): CurrentUser,
    State(pool): State<PgPool>,
    Path(garden_id): Path<i64>,
    Today(today): Today,
) -> Result<Json<SeasonsResponse>, GardenError> {
    let mut database = pool.acquire().await?;
    let growing_season = load_growing_season(&mut database, user.id, garden_id).await?;
    let seasons = load_seasons(&mut database, garden_id).await?;

    Ok(Json(SeasonsResponse::new(&growing_season, seasons, today)))
}

pub async fn load_growing_season(
    database: &mut PgConnection,
    user_id: i64,
    garden_id: i64,
) -> Result<GrowingSeason, GardenError> {
    let growing_season = sqlx::query_as(
        "SELECT growing_season_start, growing_season_end
         FROM gardens
         WHERE id = $1 AND user_id = $2",
    )
    .bind(garden_id)
    .bind(user_id)
    .fetch_optional(database)
    .await?
    .ok_or(GardenError::GardenNotFound)?;

    Ok(growing_season)
}
