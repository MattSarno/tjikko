use serde::Serialize;

use super::{
    calendar::{Date, MonthDay},
    garden_error::GardenError,
};

#[derive(Serialize)]
pub struct GrowingSeason {
    start: MonthDay,
    end: MonthDay,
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

#[derive(Serialize)]
pub struct Season {
    start: Date,
    end: Date,
}
