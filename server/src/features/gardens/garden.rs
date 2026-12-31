use serde::Serialize;

use super::{garden_error::GardenError, growing_season::GrowingSeason, seasons::Season};

const LONGEST_NAME: usize = 80;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Garden {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    pub name: String,
    pub growing_season: GrowingSeason,
    pub seasons: Vec<Season>,
}

impl Garden {
    pub fn check_name(name: &str) -> Result<String, GardenError> {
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

        Ok(name.to_string())
    }

    pub fn is_same_as(&self, other: &Self) -> bool {
        self.name == other.name
            && self.growing_season == other.growing_season
            && self.seasons == other.seasons
    }
}
