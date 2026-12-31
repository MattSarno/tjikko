use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::garden_error::GardenError;
use crate::features::time::{Date, MonthDay};

const YEARS_ALLOWED: RangeInclusive<u32> = 2000..=9998;

#[derive(PartialEq, Serialize, sqlx::FromRow)]
pub struct GrowingSeason {
    #[sqlx(rename = "growing_season_start", try_from = "String")]
    pub start: MonthDay,
    #[sqlx(rename = "growing_season_end", try_from = "String")]
    pub end: MonthDay,
}

impl GrowingSeason {
    pub fn parse(sent: &SentGrowingSeason) -> Result<Self, GardenError> {
        let start = MonthDay::parse_yearly(&sent.start).ok_or(GardenError::StartNotAllowed)?;
        let end = MonthDay::parse_yearly(&sent.end).ok_or(GardenError::EndNotAllowed)?;

        if start == end {
            return Err(GardenError::DatesAreTheSame);
        }

        Ok(Self { start, end })
    }

    pub fn check_season(&self, season: &Season) -> Result<(), GardenError> {
        let is_allowed =
            YEARS_ALLOWED.contains(&season.end.year) && *season == self.season_for(season.end);

        is_allowed
            .then_some(())
            .ok_or(GardenError::SeasonNotAllowed)
    }

    pub fn check_seasons(&self, seasons: &[Season]) -> Result<(), GardenError> {
        for season in seasons {
            self.check_season(season)?;
        }

        let in_order = seasons.is_sorted_by(|earlier, later| earlier.end < later.end);
        if seasons.is_empty() || !in_order {
            return Err(GardenError::SeasonNotAllowed);
        }

        Ok(())
    }

    pub fn next_season(&self, saved_seasons: &[Season], today: Date) -> Season {
        let not_over_yet = self.season_for(today);

        match saved_seasons.last() {
            Some(latest) if saved_seasons.contains(&not_over_yet) => self.season_for(Date {
                year: latest.end.year + 1,
                month_day: self.end,
            }),
            _ => not_over_yet,
        }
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

#[derive(Deserialize, PartialEq, Serialize, sqlx::FromRow)]
pub struct Season {
    #[sqlx(rename = "starts_on", try_from = "String")]
    pub start: Date,
    #[sqlx(rename = "ends_on", try_from = "String")]
    pub end: Date,
}

#[derive(Deserialize)]
pub struct SentGrowingSeason {
    pub start: String,
    pub end: String,
}
