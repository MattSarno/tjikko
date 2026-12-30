use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};

use super::{
    calendar::Date,
    garden_error::GardenError,
    growing_season::{GrowingSeason, Season},
    load_gardens::load_seasons,
    season_error::SeasonError,
    season_limit::can_add_season,
    today::check_today,
};
use crate::features::accounts::CurrentUser;

#[derive(Deserialize)]
pub struct SeasonsToGet {
    today: String,
}

#[derive(Serialize)]
pub struct GardenSeasons {
    seasons: Vec<Season>,
    next: Option<Season>,
}

impl GardenSeasons {
    pub fn new(growing_season: &GrowingSeason, seasons: Vec<Season>, today: Date) -> Self {
        let next = growing_season.next_season(&seasons, today);
        let next = can_add_season(&next, &seasons, today).then_some(next);

        Self { seasons, next }
    }
}

pub async fn get_seasons(
    CurrentUser(user): CurrentUser,
    State(pool): State<PgPool>,
    Path(garden_id): Path<i64>,
    Query(asked): Query<SeasonsToGet>,
) -> Result<Json<GardenSeasons>, SeasonError> {
    let today = check_today(&asked.today)?;

    let mut database = pool.acquire().await?;
    let growing_season = load_growing_season(&mut database, user.id, garden_id).await?;
    let seasons = load_seasons(&mut database, garden_id).await?;

    Ok(Json(GardenSeasons::new(&growing_season, seasons, today)))
}

pub async fn load_growing_season(
    database: &mut PgConnection,
    user_id: i64,
    garden_id: i64,
) -> Result<GrowingSeason, SeasonError> {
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
