use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "problem", rename_all = "kebab-case")]
pub enum GardenError {
    NameMissing,
    NameTooLong,
    NameHasControlCharacters,
    DatesAreTheSame,
    SeasonNotAllowed,
    AccountFull,
    GardenNotFound,
    TooFarAhead,
    #[serde(skip)]
    Database(sqlx::Error),
}

impl From<sqlx::Error> for GardenError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for GardenError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::Database(error) => {
                eprintln!("Could not load or save a garden's details.\n{error}");
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            Self::GardenNotFound => StatusCode::NOT_FOUND,
            Self::AccountFull | Self::TooFarAhead => StatusCode::CONFLICT,
            _ => StatusCode::BAD_REQUEST,
        };

        (status, Json(self)).into_response()
    }
}
