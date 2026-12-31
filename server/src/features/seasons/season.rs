use serde::{Deserialize, Serialize};

use crate::features::time::Date;

#[derive(Deserialize, PartialEq, Serialize, sqlx::FromRow)]
pub struct Season {
    #[sqlx(rename = "starts_on", try_from = "String")]
    pub start: Date,
    #[sqlx(rename = "ends_on", try_from = "String")]
    pub end: Date,
}
