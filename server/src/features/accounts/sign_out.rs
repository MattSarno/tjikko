use axum::{extract::State, http::StatusCode};
use axum_extra::extract::CookieJar;
use sqlx::PgPool;

use super::{end_session, session_id::SessionId};

pub async fn sign_out(
    State(pool): State<PgPool>,
    cookies: CookieJar,
) -> Result<(StatusCode, CookieJar), StatusCode> {
    let Some(session_id) = SessionId::from_cookies(&cookies) else {
        return Ok((StatusCode::NO_CONTENT, cookies));
    };

    end_session(&pool, &session_id).await.map_err(|error| {
        eprintln!("Could not sign someone out.\n{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let without_session = cookies.remove(session_id.to_cookie());
    Ok((StatusCode::NO_CONTENT, without_session))
}
