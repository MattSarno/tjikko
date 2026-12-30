use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use super::garden_error::GardenError;

pub enum SeasonError {
    Refused(GardenError),
    Database(sqlx::Error),
}

impl From<GardenError> for SeasonError {
    fn from(error: GardenError) -> Self {
        Self::Refused(error)
    }
}

impl From<sqlx::Error> for SeasonError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for SeasonError {
    fn into_response(self) -> Response {
        match self {
            Self::Refused(error) => error.into_response(),
            Self::Database(error) => {
                eprintln!("Could not load or add a garden's seasons.\n{error}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}
