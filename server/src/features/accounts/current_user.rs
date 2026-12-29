use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::{StatusCode, request::Parts},
};
use axum_extra::extract::CookieJar;
use sqlx::PgPool;

use super::{User, resume_session, session_id::SessionId};

pub struct CurrentUser(pub User);

impl FromRequestParts<PgPool> for CurrentUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, StatusCode> {
        find_current_user(parts, pool)
            .await?
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

impl OptionalFromRequestParts<PgPool> for CurrentUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &PgPool,
    ) -> Result<Option<Self>, StatusCode> {
        find_current_user(parts, pool).await
    }
}

async fn find_current_user(
    parts: &Parts,
    pool: &PgPool,
) -> Result<Option<CurrentUser>, StatusCode> {
    let cookies = CookieJar::from_headers(&parts.headers);
    let Some(session_id) = SessionId::from_cookies(&cookies) else {
        return Ok(None);
    };

    let user = resume_session(pool, &session_id).await.map_err(|error| {
        eprintln!("Could not look up who is signed in.\n{error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(user.map(CurrentUser))
}
