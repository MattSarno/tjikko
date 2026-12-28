use serde::Serialize;

use super::{
    calendar::{Date, MonthDay},
    garden_error::GardenError,
};

#[derive(Serialize, sqlx::FromRow)]
pub struct GrowingSeason {
    #[sqlx(rename = "growing_season_start", try_from = "String")]
    pub start: MonthDay,
    #[sqlx(rename = "growing_season_end", try_from = "String")]
    pub end: MonthDay,
}

impl GrowingSeason {
    pub fn new(start: MonthDay, end: MonthDay) -> Result<Self, GardenError> {
        if start == end {
            return Err(GardenError::DatesAreTheSame);
        }

        Ok(Self { start, end })
    }

    pub fn season_for(&self, today: Date) -> Season {
        let ended_this_year = today.month_day > self.end;
        let end_year = if ended_this_year {
            today.year + 1
        } else {
            today.year
        };

        let crosses_new_year = self.start > self.end;
        let start_year = if crosses_new_year {
            end_year.saturating_sub(1)
        } else {
            end_year
        };

        Season {
            start: Date {
                year: start_year,
                month_day: self.start,
            },
            end: Date {
                year: end_year,
                month_day: self.end,
            },
        }
    }
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Season {
    #[sqlx(rename = "starts_on", try_from = "String")]
    pub start: Date,
    #[sqlx(rename = "ends_on", try_from = "String")]
    pub end: Date,
}
