use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;

use super::possible_email::is_possible_email;
use crate::features::sign_in_codes::SignInCodes;

#[derive(Deserialize)]
pub struct CodeRequest {
    email: String,
}

pub async fn ask_for_code(
    State(codes): State<SignInCodes>,
    Json(request): Json<CodeRequest>,
) -> StatusCode {
    if !is_possible_email(&request.email) {
        return StatusCode::BAD_REQUEST;
    }

    match codes.send(&request.email).await {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(message) => {
            eprintln!("{message}");
            StatusCode::BAD_GATEWAY
        }
    }
}
