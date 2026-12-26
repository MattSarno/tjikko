use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
    response,
};
use axum_extra::extract::CookieJar;
use serde::Deserialize;
use sqlx::PgPool;

use super::{SignInLimits, possible_email::is_possible_email, start_session};
use crate::features::sign_in_codes::{CodeCheck, SignInCodes};

#[derive(Deserialize)]
pub struct SignInRequest {
    email: String,
    code: String,
}

pub async fn sign_in(
    State((pool, limits, codes)): State<(PgPool, SignInLimits, SignInCodes)>,
    headers: HeaderMap,
    Json(request): Json<SignInRequest>,
) -> response::Result<(StatusCode, CookieJar)> {
    if !is_possible_email(&request.email) {
        return Err(StatusCode::BAD_REQUEST.into());
    }

    limits.count_code_try(&request.email, &headers).await?;

    let check = codes
        .verify(&request.email, &request.code)
        .await
        .map_err(|message| {
            eprintln!("{message}");
            StatusCode::BAD_GATEWAY
        })?;

    let user = match check {
        CodeCheck::Right(user) => user,
        CodeCheck::Bad => return Err(StatusCode::UNAUTHORIZED.into()),
        CodeCheck::Malformed => return Err(StatusCode::BAD_REQUEST.into()),
        CodeCheck::LimitReached => return Err(StatusCode::TOO_MANY_REQUESTS.into()),
    };

    let session_id = start_session(&pool, &user.auth_provider_id, &user.email)
        .await
        .map_err(|error| {
            eprintln!("Could not start a session.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let cookies = CookieJar::new().add(session_id.to_cookie());
    Ok((StatusCode::NO_CONTENT, cookies))
}
