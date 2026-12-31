use axum::Json;
use serde::Deserialize;

use super::{
    garden_error::GardenError, get_seasons::GardenSeasons, growing_season::GrowingSeason,
    seasons::Season,
};
use crate::features::time::Today;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserGarden {
    growing_season: GrowingSeason,
    seasons: Vec<Season>,
}

pub async fn get_seasons_browser(
    Today(today): Today,
    Json(garden): Json<BrowserGarden>,
) -> Result<Json<GardenSeasons>, GardenError> {
    let BrowserGarden {
        growing_season,
        seasons,
    } = garden;
    growing_season.check_dates()?;
    growing_season.check_seasons(&seasons)?;

    Ok(Json(GardenSeasons::new(&growing_season, seasons, today)))
}
