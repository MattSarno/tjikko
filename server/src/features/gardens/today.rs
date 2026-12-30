use super::garden_error::GardenError;
use crate::features::time::Date;

pub fn check_today(today: &str) -> Result<Date, GardenError> {
    Date::parse_in_allowed_years(today).ok_or(GardenError::TodayNotAllowed)
}
