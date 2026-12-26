use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use serde::Deserialize;
use sqlx::PgPool;

use super::{
    possible_email::is_possible_email,
    session_id::{SESSION_COOKIE, SessionId},
    start_session,
};
use crate::features::sign_in_codes::SignInCodes;

const CODE_LENGTH: usize = 6;

#[derive(Deserialize)]
pub struct SignInRequest {
    email: String,
    code: String,
}

pub async fn sign_in(
    State((pool, codes)): State<(PgPool, SignInCodes)>,
    Json(request): Json<SignInRequest>,
) -> Result<(StatusCode, CookieJar), StatusCode> {
    if !is_possible_email(&request.email) || !is_possible_code(&request.code) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let user = codes
        .verify(&request.email, &request.code)
        .await
        .map_err(|message| {
            eprintln!("{message}");
            StatusCode::BAD_GATEWAY
        })?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let session_id = start_session(&pool, &user.auth_provider_id, &user.email)
        .await
        .map_err(|error| {
            eprintln!("Could not start a session.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let cookies = CookieJar::new().add(session_cookie(&session_id));
    Ok((StatusCode::NO_CONTENT, cookies))
}

fn is_possible_code(code: &str) -> bool {
    code.len() == CODE_LENGTH && code.chars().all(|digit| digit.is_ascii_digit())
}

fn session_cookie(session_id: &SessionId) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, session_id.as_str().to_string()))
        .path("/")
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Lax)
        .build()
}
