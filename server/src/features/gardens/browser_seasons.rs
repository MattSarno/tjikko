use axum::Json;
use serde::Deserialize;

use super::{
    garden_error::GardenError,
    get_seasons::GardenSeasons,
    growing_season::{GrowingSeason, SentGrowingSeason},
    season_limit::can_add_season,
    seasons::Season,
};
use crate::features::time::Today;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserGarden {
    growing_season: SentGrowingSeason,
    seasons: Vec<Season>,
    season_to_add: Option<Season>,
}

pub async fn browser_seasons(
    Today(today): Today,
    Json(sent): Json<BrowserGarden>,
) -> Result<Json<GardenSeasons>, GardenError> {
    let growing_season = GrowingSeason::parse(&sent.growing_season)?;
    let mut seasons = sent.seasons;
    growing_season.check_seasons(&seasons)?;

    if let Some(season) = sent.season_to_add {
        growing_season.check_season(&season)?;
        if !seasons.contains(&season) {
            if !can_add_season(&season, &growing_season, &seasons, today) {
                return Err(GardenError::TooFarAhead);
            }
            seasons.push(season);
            seasons.sort_by_key(|season| season.ends_on.year);
        }
    }

    Ok(Json(GardenSeasons::new(&growing_season, seasons, today)))
}
