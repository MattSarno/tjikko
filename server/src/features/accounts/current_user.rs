use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};
use axum_extra::extract::CookieJar;
use sqlx::PgPool;

use super::{User, resume_session, session_id::SessionId};

pub struct CurrentUser(pub User);

impl FromRequestParts<PgPool> for CurrentUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, StatusCode> {
        let cookies = CookieJar::from_headers(&parts.headers);
        let Some(session_id) = SessionId::from_cookies(&cookies) else {
            return Err(StatusCode::UNAUTHORIZED);
        };

        match resume_session(pool, &session_id).await {
            Ok(Some(user)) => Ok(Self(user)),
            Ok(None) => Err(StatusCode::UNAUTHORIZED),
            Err(error) => {
                eprintln!("Could not look up who is signed in.\n{error}");
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}
