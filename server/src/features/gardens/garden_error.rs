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
}

impl IntoResponse for GardenError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, Json(self)).into_response()
    }
}
