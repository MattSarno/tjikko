use serde::Serialize;

use super::{garden_error::GardenError, growing_season::GrowingSeason, seasons::Season};
use crate::features::time::Date;

const LONGEST_NAME: usize = 80;
const SEASONS_AHEAD: usize = 1;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Garden {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    pub name: GardenName,
    pub growing_season: GrowingSeason,
    pub seasons: Vec<Season>,
}

impl Garden {
    pub fn is_same_as(&self, other: &Self) -> bool {
        self.name == other.name
            && self.growing_season == other.growing_season
            && self.seasons == other.seasons
    }
}

#[derive(PartialEq, Serialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct GardenName(String);

impl GardenName {
    pub fn new(name: &str) -> Result<Self, GardenError> {
        if name.chars().count() > LONGEST_NAME {
            return Err(GardenError::NameTooLong);
        }

        let name = name.trim();
        if name.is_empty() {
            return Err(GardenError::NameMissing);
        }
        if name.contains(char::is_control) {
            return Err(GardenError::NameHasControlCharacters);
        }

        Ok(Self(name.to_string()))
    }
}

pub fn next_season(
    growing_season: &GrowingSeason,
    saved_seasons: &[Season],
    today: Date,
) -> Season {
    let not_over_yet = growing_season.season_for(today);

    match saved_seasons.last() {
        Some(latest) if saved_seasons.contains(&not_over_yet) => growing_season.season_for(Date {
            year: latest.ends_on.year + 1,
            month_day: growing_season.end,
        }),
        _ => not_over_yet,
    }
}

pub fn can_add_season(
    season: &Season,
    growing_season: &GrowingSeason,
    saved_seasons: &[Season],
    today: Date,
) -> bool {
    let has_begun = season.starts_on <= today;
    let is_next = *season == next_season(growing_season, saved_seasons, today);
    let mut seasons_ahead = 0;
    for saved in saved_seasons {
        if saved.starts_on > today {
            seasons_ahead += 1;
        }
    }

    has_begun || (is_next && seasons_ahead < SEASONS_AHEAD)
}
