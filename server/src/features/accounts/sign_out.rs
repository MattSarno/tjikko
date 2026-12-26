use axum::{extract::State, http::StatusCode};
use axum_extra::extract::CookieJar;
use sqlx::PgPool;

use super::session_id::SessionId;

pub async fn sign_out(
    State(pool): State<PgPool>,
    cookies: CookieJar,
) -> Result<(StatusCode, CookieJar), StatusCode> {
    let Some(session_id) = SessionId::from_cookies(&cookies) else {
        return Ok((StatusCode::NO_CONTENT, cookies));
    };

    sqlx::query("DELETE FROM sessions WHERE id_hash = $1")
        .bind(session_id.hash())
        .execute(&pool)
        .await
        .map_err(|error| {
            eprintln!("Could not sign someone out.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let without_session = cookies.remove(session_id.to_cookie());
    Ok((StatusCode::NO_CONTENT, without_session))
}
