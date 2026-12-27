use axum::Json;
use serde::{Deserialize, Serialize};

use super::{
    calendar::{Date, MonthDay},
    garden_error::GardenError,
    garden_name::check_name,
    growing_season::{GrowingSeason, Season},
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGarden {
    name: String,
    growing_season: NewGrowingSeason,
    today: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Garden {
    name: String,
    growing_season: GrowingSeason,
    seasons: Vec<Season>,
}

#[derive(Deserialize)]
struct NewGrowingSeason {
    start: String,
    end: String,
}

pub async fn create_garden(Json(new): Json<NewGarden>) -> Result<Json<Garden>, GardenError> {
    let name = check_name(&new.name)?;
    let start =
        MonthDay::parse_yearly(&new.growing_season.start).ok_or(GardenError::StartNotAllowed)?;
    let end = MonthDay::parse_yearly(&new.growing_season.end).ok_or(GardenError::EndNotAllowed)?;
    let today = Date::parse(&new.today).ok_or(GardenError::TodayNotAllowed)?;

    let growing_season = GrowingSeason::new(start, end)?;
    let first_season = growing_season.season_for(today);

    Ok(Json(Garden {
        name,
        growing_season,
        seasons: vec![first_season],
    }))
}
