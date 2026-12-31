use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response,
};
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{
    SignInLimits, code_requests::remember_browser, possible_email::is_possible_email,
    sign_in_limits::RetryAfter,
};
use crate::features::sign_in_codes::{CodeDelivery, SignInCodes};

#[derive(Deserialize)]
pub struct AskForCodeRequest {
    email: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentCode {
    code_length: usize,
}

pub async fn ask_for_code(
    State((pool, limits, codes)): State<(PgPool, SignInLimits, SignInCodes)>,
    headers: HeaderMap,
    Json(request): Json<AskForCodeRequest>,
) -> response::Result<(Option<RetryAfter>, CookieJar, Json<SentCode>)> {
    if !is_possible_email(&request.email) {
        return Err(StatusCode::BAD_REQUEST.into());
    }

    let retry_after = limits.count_code_request(&request.email, &headers).await?;

    let code_length = match codes.send(&request.email).await {
        CodeDelivery::Sent { code_length } => code_length,
        CodeDelivery::LimitReached => {
            return Err((StatusCode::TOO_MANY_REQUESTS, retry_after, ()).into());
        }
        CodeDelivery::Unavailable => return Err((StatusCode::BAD_GATEWAY, retry_after, ()).into()),
    };

    let browser_id = remember_browser(&pool, &request.email)
        .await
        .map_err(|error| {
            eprintln!("Could not remember which browser asked for a code.\n{error}");
            (StatusCode::INTERNAL_SERVER_ERROR, retry_after.clone(), ())
        })?;

    let with_browser = CookieJar::new().add(browser_id.to_cookie());
    Ok((retry_after, with_browser, Json(SentCode { code_length })))
}
