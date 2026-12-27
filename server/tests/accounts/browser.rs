use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::COOKIE},
};
use server::features::accounts::start_session;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::pretend_neon::TRUSTED_WEBSITE;

pub async fn sign_in(pool: &PgPool, auth_provider_id: &str, email: &str) -> String {
    let session_id = start_session(pool, auth_provider_id, email).await.unwrap();
    session_id.as_str().to_string()
}

pub async fn email_shown(pool: &PgPool, session_id: &str) -> Option<String> {
    let request = Request::get("/api/session")
        .header(COOKIE, format!("__Host-session={session_id}"))
        .body(Body::empty())
        .unwrap();
    let response = server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    )
    .oneshot(request)
    .await
    .unwrap();

    if response.status() == StatusCode::UNAUTHORIZED {
        return None;
    }

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Some(String::from_utf8(body.to_vec()).unwrap())
}
