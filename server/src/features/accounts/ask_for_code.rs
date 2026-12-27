use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response,
};
use serde::{Deserialize, Serialize};

use super::{SignInLimits, possible_email::is_possible_email, sign_in_limits::RetryAfter};
use crate::features::sign_in_codes::{CodeDelivery, SignInCodes};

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
) -> response::Result<(Option<RetryAfter>, Json<SentCode>)> {
    if !is_possible_email(&request.email) {
        return Err(StatusCode::BAD_REQUEST.into());
    }

    let retry_after = limits.count_code_request(&request.email, &headers).await?;

    match codes.send(&request.email).await {
        CodeDelivery::Sent { code_length } => Ok((retry_after, Json(SentCode { code_length }))),
        CodeDelivery::LimitReached => Err((StatusCode::TOO_MANY_REQUESTS, retry_after, ()).into()),
        CodeDelivery::Unavailable => Err((StatusCode::BAD_GATEWAY, retry_after, ()).into()),
    }
}
