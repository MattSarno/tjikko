use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response,
};
use serde::{Deserialize, Serialize};

use super::{SignInLimits, possible_email::is_possible_email};
use crate::features::sign_in_codes::{CODE_LENGTH, CodeDelivery, SignInCodes};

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
    State((limits, codes)): State<(SignInLimits, SignInCodes)>,
    headers: HeaderMap,
    Json(request): Json<CodeRequest>,
) -> response::Result<Json<SentCode>> {
    if !is_possible_email(&request.email) {
        return Err(StatusCode::BAD_REQUEST.into());
    }

    limits.count_code_request(&request.email, &headers).await?;

    let delivery = codes.send(&request.email).await.map_err(|message| {
        eprintln!("{message}");
        StatusCode::BAD_GATEWAY
    })?;

    match delivery {
        CodeDelivery::Sent => Ok(Json(SentCode {
            code_length: CODE_LENGTH,
        })),
        CodeDelivery::LimitReached => Err(StatusCode::TOO_MANY_REQUESTS.into()),
    }
}
