use axum::{Json, extract::State, response};
use serde::Deserialize;
use sqlx::PgPool;

use super::{
    add_to_account::add_to_account,
    garden::Garden,
    garden_error::GardenError,
    garden_name::check_name,
    growing_season::{Dates, GrowingSeason},
    today::check_today,
};
use crate::features::accounts::CurrentUser;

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
        Seasons::Missing { today } => growing_season.season_for(check_today(&today)?),
        Seasons::Included { seasons } => {
            let [season] = &seasons[..] else {
                return Err(GardenError::SeasonNotAllowed);
            };
            growing_season.check_season(season)?
        }
    };

    Ok(Garden {
        id: None,
        name,
        growing_season,
        seasons: vec![season],
    })
}
