use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{self, ErrorResponse},
};
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::{
    SignInLimits, browser_id::BrowserId, code_requests::is_latest_browser_to_ask, end_session,
    possible_email::is_possible_email, session_id::SessionId, start_session,
};
use crate::features::sign_in_codes::{CodeCheck, SignInCodes};

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum BadCodeReason {
    Wrong,
    Expired,
    TooManyTries,
}

#[derive(Deserialize)]
pub struct SignInRequest {
    email: String,
    code: String,
}

#[derive(Serialize)]
struct BadCode {
    reason: BadCodeReason,
}

pub async fn sign_in(
    State((pool, limits, codes)): State<(PgPool, SignInLimits, SignInCodes)>,
    headers: HeaderMap,
    cookies: CookieJar,
    Json(request): Json<SignInRequest>,
) -> response::Result<(StatusCode, CookieJar)> {
    if !is_possible_email(&request.email) {
        return Err(StatusCode::BAD_REQUEST.into());
    }

    if !asked_for_code(&pool, &request.email, &cookies).await? {
        return Err(bad_code(BadCodeReason::Expired));
    }

    limits.count_code_try(&request.email, &headers).await?;

    let user = match codes.verify(&request.email, &request.code).await {
        CodeCheck::Right(user) => user,
        CodeCheck::Wrong => return Err(bad_code(BadCodeReason::Wrong)),
        CodeCheck::Expired => return Err(bad_code(BadCodeReason::Expired)),
        CodeCheck::TooManyTries => return Err(bad_code(BadCodeReason::TooManyTries)),
        CodeCheck::Malformed => return Err(StatusCode::BAD_REQUEST.into()),
        CodeCheck::LimitReached => return Err(StatusCode::TOO_MANY_REQUESTS.into()),
        CodeCheck::Unavailable => return Err(StatusCode::BAD_GATEWAY.into()),
    };

    if let Some(previous) = SessionId::from_cookies(&cookies) {
        end_session(&pool, &previous).await.map_err(|error| {
            eprintln!("Could not end the previous session.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    }

    let session_id = start_session(&pool, &user.auth_provider_id, &user.email)
        .await
        .map_err(|error| {
            eprintln!("Could not start a session.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let with_session = CookieJar::new().add(session_id.to_cookie());
    Ok((StatusCode::NO_CONTENT, with_session))
}

async fn asked_for_code(
    pool: &PgPool,
    email: &str,
    cookies: &CookieJar,
) -> Result<bool, StatusCode> {
    let Some(browser_id) = BrowserId::from_cookies(cookies) else {
        return Ok(false);
    };

    is_latest_browser_to_ask(pool, email, &browser_id)
        .await
        .map_err(|error| {
            eprintln!("Could not check which browser asked for a code.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

fn bad_code(reason: BadCodeReason) -> ErrorResponse {
    (StatusCode::UNAUTHORIZED, Json(BadCode { reason })).into()
}
