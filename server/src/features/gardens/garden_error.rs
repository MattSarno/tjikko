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
    StartNotAllowed,
    EndNotAllowed,
    DatesAreTheSame,
    TodayNotAllowed,
    SeasonNotAllowed,
    AccountFull,
}

impl IntoResponse for GardenError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::AccountFull => StatusCode::CONFLICT,
            _ => StatusCode::BAD_REQUEST,
        };

        (status, Json(self)).into_response()
    }
}
