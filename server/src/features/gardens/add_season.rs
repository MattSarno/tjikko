use axum::{
    Json,
    extract::{Path, State},
};
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};

use super::{
    garden_error::GardenError,
    get_seasons::{GardenSeasons, load_growing_season},
    season_error::SeasonError,
    season_limit::can_add_season,
    seasons::{Season, load_seasons, save_season},
};
use crate::features::{
    accounts::CurrentUser,
    time::{Date, Today},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddSeasonRequest {
    starts_on: Date,
    ends_on: Date,
}

pub async fn add_season(
    CurrentUser(user): CurrentUser,
    State(pool): State<PgPool>,
    Path(garden_id): Path<i64>,
    Today(today): Today,
    Json(request): Json<AddSeasonRequest>,
) -> Result<Json<GardenSeasons>, SeasonError> {
    let AddSeasonRequest { starts_on, ends_on } = request;
    let season = Season { starts_on, ends_on };

    let mut transaction = pool.begin().await?;
    wait_for_other_seasons(&mut transaction, user.id, garden_id).await?;

    let growing_season = load_growing_season(&mut transaction, user.id, garden_id).await?;
    let seasons = load_seasons(&mut transaction, garden_id).await?;

    growing_season.check_season(&season)?;
    if seasons.contains(&season) {
        return Ok(Json(GardenSeasons::new(&growing_season, seasons, today)));
    }
    if !can_add_season(&season, &growing_season, &seasons, today) {
        return Err(GardenError::TooFarAhead.into());
    }

    save_season(&mut transaction, garden_id, &season).await?;
    let seasons = load_seasons(&mut transaction, garden_id).await?;
    transaction.commit().await?;

    Ok(Json(GardenSeasons::new(&growing_season, seasons, today)))
}

async fn wait_for_other_seasons(
    database: &mut PgConnection,
    user_id: i64,
    garden_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT id FROM gardens WHERE id = $1 AND user_id = $2 FOR UPDATE")
        .bind(garden_id)
        .bind(user_id)
        .execute(database)
        .await?;

    Ok(())
}
