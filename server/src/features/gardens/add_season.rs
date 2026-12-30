use axum::{
    Json,
    extract::{Path, State},
};
use sqlx::{PgConnection, PgPool};

use super::{
    garden_error::GardenError,
    get_seasons::{GardenSeasons, load_growing_season},
    growing_season::{Dates, Season},
    load_gardens::load_seasons,
    season_error::SeasonError,
    season_limit::can_add_season,
};
use crate::features::{accounts::CurrentUser, time::Today};

pub async fn add_season(
    CurrentUser(user): CurrentUser,
    State(pool): State<PgPool>,
    Path(garden_id): Path<i64>,
    Today(today): Today,
    Json(sent): Json<Dates>,
) -> Result<Json<GardenSeasons>, SeasonError> {
    let mut transaction = pool.begin().await?;
    wait_for_other_seasons(&mut transaction, user.id, garden_id).await?;

    let growing_season = load_growing_season(&mut transaction, user.id, garden_id).await?;
    let seasons = load_seasons(&mut transaction, garden_id).await?;

    let season = growing_season.check_season(&sent)?;
    if seasons.contains(&season) {
        return Ok(Json(GardenSeasons::new(&growing_season, seasons, today)));
    }

    let has_begun = season.start <= today;
    let is_next = season == growing_season.next_season(&seasons, today);
    let skips_ahead = !has_begun && !is_next;
    if skips_ahead || !can_add_season(&season, &seasons, today) {
        return Err(GardenError::TooFarAhead.into());
    }

    save_season(&mut transaction, garden_id, &season).await?;
    let seasons = load_seasons(&mut transaction, garden_id).await?;
    transaction.commit().await?;

    Ok(Json(GardenSeasons::new(&growing_season, seasons, today)))
}

pub async fn save_season(
    database: &mut PgConnection,
    garden_id: i64,
    season: &Season,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO seasons (garden_id, starts_on, ends_on)
         VALUES ($1, $2::text::date, $3::text::date)",
    )
    .bind(garden_id)
    .bind(season.start.to_string())
    .bind(season.end.to_string())
    .execute(database)
    .await?;

    Ok(())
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
