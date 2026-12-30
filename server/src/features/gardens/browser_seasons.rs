use axum::Json;
use serde::Deserialize;

use super::{
    garden_error::GardenError,
    get_seasons::GardenSeasons,
    growing_season::{Dates, GrowingSeason},
    season_limit::can_add_season,
};
use crate::features::time::Today;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserGarden {
    growing_season: Dates,
    seasons: Vec<Dates>,
    season_to_add: Option<Dates>,
}

pub async fn browser_seasons(
    Today(today): Today,
    Json(sent): Json<BrowserGarden>,
) -> Result<Json<GardenSeasons>, GardenError> {
    let growing_season = GrowingSeason::parse(&sent.growing_season)?;
    let mut seasons = growing_season.check_seasons(&sent.seasons)?;

    if let Some(dates) = sent.season_to_add {
        let season = growing_season.check_season(&dates)?;
        if !seasons.contains(&season) {
            if !can_add_season(&season, &growing_season, &seasons, today) {
                return Err(GardenError::TooFarAhead);
            }
            seasons.push(season);
            seasons.sort_by_key(|season| season.end.year);
        }
    }

    Ok(Json(GardenSeasons::new(&growing_season, seasons, today)))
}
