use axum::Json;
use serde::Deserialize;

use super::{
    garden_error::GardenError, get_seasons::SeasonsResponse, growing_season::GrowingSeason,
    seasons::Season,
};
use crate::features::time::{MonthDay, Today};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSeasonsBrowserRequest {
    growing_season: GrowingSeasonRequest,
    seasons: Vec<Season>,
}

#[derive(Deserialize)]
struct GrowingSeasonRequest {
    start: MonthDay,
    end: MonthDay,
}

pub async fn get_seasons_browser(
    Today(today): Today,
    Json(request): Json<GetSeasonsBrowserRequest>,
) -> Result<Json<SeasonsResponse>, GardenError> {
    let GetSeasonsBrowserRequest {
        growing_season,
        seasons,
    } = request;
    let growing_season = GrowingSeason::new(growing_season.start, growing_season.end)?;
    growing_season.check_seasons(&seasons)?;

    Ok(Json(SeasonsResponse::new(&growing_season, seasons, today)))
}
