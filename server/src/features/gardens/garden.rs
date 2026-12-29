use serde::Serialize;

use super::growing_season::{GrowingSeason, Season};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Garden {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    pub name: String,
    pub growing_season: GrowingSeason,
    pub seasons: Vec<Season>,
}
