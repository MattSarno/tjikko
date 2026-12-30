use super::{calendar::Date, garden_error::GardenError};

pub fn check_today(today: &str) -> Result<Date, GardenError> {
    Date::parse_in_allowed_years(today).ok_or(GardenError::TodayNotAllowed)
}
