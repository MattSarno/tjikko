use super::garden_error::GardenError;

const LONGEST_NAME: usize = 80;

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
