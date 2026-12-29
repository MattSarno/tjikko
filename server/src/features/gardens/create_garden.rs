use std::ops::RangeInclusive;

use axum::{Json, extract::State, http::StatusCode, response};
use serde::Deserialize;
use sqlx::PgPool;

use super::{
    calendar::{Date, MonthDay},
    garden::Garden,
    garden_error::GardenError,
    garden_name::check_name,
    growing_season::GrowingSeason,
    save_garden::save_garden,
};
use crate::features::accounts::CurrentUser;

const LATEST_SEASON_YEAR: u32 = 9999;
const YEARS_ALLOWED: RangeInclusive<u32> = 2000..=LATEST_SEASON_YEAR - 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGarden {
    name: String,
    growing_season: NewGrowingSeason,
    today: String,
}

#[derive(Deserialize)]
struct NewGrowingSeason {
    start: String,
    end: String,
}

pub async fn create_garden(
    user: Option<CurrentUser>,
    State(pool): State<PgPool>,
    Json(new): Json<NewGarden>,
) -> response::Result<Json<Garden>> {
    let mut garden = check_garden(new)?;

    if let Some(CurrentUser(user)) = user {
        let id = save_garden(&pool, user.id, &garden)
            .await
            .map_err(|error| {
                eprintln!("Could not save a garden.\n{error}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        garden.id = Some(id);
    }

    Ok(Json(garden))
}

fn check_garden(new: NewGarden) -> Result<Garden, GardenError> {
    let name = check_name(&new.name)?;
    let start =
        MonthDay::parse_yearly(&new.growing_season.start).ok_or(GardenError::StartNotAllowed)?;
    let end = MonthDay::parse_yearly(&new.growing_season.end).ok_or(GardenError::EndNotAllowed)?;
    let today = Date::parse(&new.today)
        .filter(|today| YEARS_ALLOWED.contains(&today.year))
        .ok_or(GardenError::TodayNotAllowed)?;

    let growing_season = GrowingSeason::new(start, end)?;
    let first_season = growing_season.season_for(today);

    Ok(Garden {
        id: None,
        name,
        growing_season,
        seasons: vec![first_season],
    })
}
