use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

use super::possible_email::is_possible_email;
use crate::features::sign_in_codes::{CODE_LENGTH, SignInCodes};

#[derive(Deserialize)]
pub struct CodeRequest {
    email: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentCode {
    code_length: usize,
}

pub async fn ask_for_code(
    State(codes): State<SignInCodes>,
    Json(request): Json<CodeRequest>,
) -> Result<Json<SentCode>, StatusCode> {
    if !is_possible_email(&request.email) {
        return Err(StatusCode::BAD_REQUEST);
    }

    codes.send(&request.email).await.map_err(|message| {
        eprintln!("{message}");
        StatusCode::BAD_GATEWAY
    })?;

    Ok(Json(SentCode {
        code_length: CODE_LENGTH,
    }))
}
