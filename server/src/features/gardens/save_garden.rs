use std::ops::RangeInclusive;

use axum::{Json, extract::State, response};
use serde::Deserialize;
use sqlx::PgPool;

use super::{
    add_to_account::add_to_account,
    calendar::Date,
    garden::Garden,
    garden_error::GardenError,
    garden_name::check_name,
    growing_season::{Dates, GrowingSeason, Season},
};
use crate::features::accounts::CurrentUser;

const LATEST_SEASON_YEAR: u32 = 9999;
const YEARS_ALLOWED: RangeInclusive<u32> = 2000..=LATEST_SEASON_YEAR - 1;
const LAST_YEARS_ALLOWED: RangeInclusive<u32> = 2000..=LATEST_SEASON_YEAR;

#[derive(Deserialize)]
#[serde(untagged)]
enum Seasons {
    Missing { today: String },
    Included { seasons: Vec<Dates> },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GardenToSave {
    name: String,
    growing_season: Dates,
    #[serde(flatten)]
    seasons: Seasons,
}

pub async fn save_garden(
    user: Option<CurrentUser>,
    State(pool): State<PgPool>,
    Json(sent): Json<GardenToSave>,
) -> response::Result<Json<Garden>> {
    let garden = check_garden(sent)?;

    match user {
        Some(CurrentUser(user)) => Ok(Json(add_to_account(&pool, user.id, garden).await?)),
        None => Ok(Json(garden)),
    }
}

fn check_garden(sent: GardenToSave) -> Result<Garden, GardenError> {
    let name = check_name(&sent.name)?;
    let growing_season = GrowingSeason::parse(&sent.growing_season)?;
    let season = match sent.seasons {
        Seasons::Missing { today } => {
            first_season(&today, &growing_season).ok_or(GardenError::TodayNotAllowed)?
        }
        Seasons::Included { seasons } => {
            check_season(&seasons, &growing_season).ok_or(GardenError::SeasonNotAllowed)?
        }
    };

    Ok(Garden {
        id: None,
        name,
        growing_season,
        seasons: vec![season],
    })
}

fn first_season(today: &str, growing_season: &GrowingSeason) -> Option<Season> {
    let today = Date::parse(today)?;

    YEARS_ALLOWED
        .contains(&today.year)
        .then(|| growing_season.season_for(today))
}

fn check_season(seasons: &[Dates], growing_season: &GrowingSeason) -> Option<Season> {
    let [season] = seasons else { return None };
    let season = Season {
        start: Date::parse(&season.start)?,
        end: Date::parse(&season.end)?,
    };

    let is_allowed = LAST_YEARS_ALLOWED.contains(&season.end.year)
        && season == growing_season.season_for(season.end);

    is_allowed.then_some(season)
}
