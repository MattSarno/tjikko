use axum::Json;
use serde::Deserialize;

use super::{
    garden::can_add_season, garden_error::GardenError, get_seasons::SeasonsResponse,
    growing_season::GrowingSeason, seasons::Season,
};
use crate::features::time::{MonthDay, Today};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddSeasonBrowserRequest {
    growing_season: GrowingSeasonRequest,
    seasons: Vec<Season>,
    season_to_add: Season,
}

#[derive(Deserialize)]
struct GrowingSeasonRequest {
    start: MonthDay,
    end: MonthDay,
}

pub async fn add_season_browser(
    Today(today): Today,
    Json(request): Json<AddSeasonBrowserRequest>,
) -> Result<Json<SeasonsResponse>, GardenError> {
    let AddSeasonBrowserRequest {
        growing_season,
        mut seasons,
        season_to_add,
    } = request;
    let growing_season = GrowingSeason::new(growing_season.start, growing_season.end)?;
    growing_season.check_seasons(&seasons)?;
    growing_season.check_season(&season_to_add)?;

    if seasons.contains(&season_to_add) {
        return Ok(Json(SeasonsResponse::new(&growing_season, seasons, today)));
    }
    if !can_add_season(&season_to_add, &growing_season, &seasons, today) {
        return Err(GardenError::TooFarAhead);
    }

    seasons.push(season_to_add);
    seasons.sort_by_key(|season| season.ends_on.year);

    Ok(Json(SeasonsResponse::new(&growing_season, seasons, today)))
}
