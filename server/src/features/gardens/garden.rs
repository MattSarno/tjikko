use serde::Serialize;

use super::growing_season::GrowingSeason;
use crate::features::seasons::Season;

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
    pub fn is_same_as(&self, other: &Self) -> bool {
        self.name == other.name
            && self.growing_season == other.growing_season
            && self.seasons == other.seasons
    }
}
