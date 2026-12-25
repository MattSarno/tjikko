use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, StatusCode, header::COOKIE, request::Parts},
};
use sqlx::PgPool;

use super::{
    find_user::{User, find_user},
    session_id::SessionId,
};

pub struct CurrentUser(pub User);

impl FromRequestParts<PgPool> for CurrentUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, StatusCode> {
        let Some(session_id) = read_session_cookie(&parts.headers) else {
            return Err(StatusCode::UNAUTHORIZED);
        };

        match find_user(pool, &session_id).await {
            Ok(Some(user)) => Ok(Self(user)),
            Ok(None) => Err(StatusCode::UNAUTHORIZED),
            Err(error) => {
                eprintln!("Could not look up who is signed in.\n{error}");
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}

fn read_session_cookie(headers: &HeaderMap) -> Option<SessionId> {
    let cookies = headers.get(COOKIE)?.to_str().ok()?;

    for cookie in cookies.split("; ") {
        if let Some(id) = cookie.strip_prefix("__Host-session=") {
            return Some(SessionId::from(id.to_string()));
        }
    }

    None
}
