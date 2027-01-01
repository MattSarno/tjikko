use serde::{Deserialize, Serialize};

use crate::features::time::Date;

#[derive(Deserialize, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    #[sqlx(try_from = "String")]
    pub starts_on: Date,
    #[sqlx(try_from = "String")]
    pub ends_on: Date,
}
