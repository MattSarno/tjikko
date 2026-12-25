use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;

use crate::features::sign_in_codes::SignInCodes;

#[derive(Deserialize)]
pub struct CodeRequest {
    email: String,
}

pub async fn ask_for_code(
    State(codes): State<SignInCodes>,
    Json(request): Json<CodeRequest>,
) -> StatusCode {
    match codes.send(&request.email).await {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(message) => {
            eprintln!("{message}");
            StatusCode::BAD_GATEWAY
        }
    }
}
