use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    browser::{email_shown, sign_in},
    pretend_neon::TRUSTED_WEBSITE,
};

#[sqlx::test]
async fn visitor_without_session_is_unauthorized(pool: PgPool) {
    let request = Request::get("/api/session").body(Body::empty()).unwrap();
    let response = server::app(
        pool,
        TRUSTED_WEBSITE.to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    )
    .oneshot(request)
    .await
    .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn unknown_session_has_no_user(pool: PgPool) {
    sign_in(&pool, "fern-id", "fern@example.com").await;

    let made_up = "a".repeat(64);
    assert_eq!(email_shown(&pool, &made_up).await, None);
}

#[sqlx::test]
async fn stored_hash_cannot_sign_in(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let (as_hex, as_text): (String, String) =
        sqlx::query_as("SELECT encode(id_hash, 'hex'), encode(id_hash, 'escape') FROM sessions")
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(email_shown(&pool, &as_hex).await, None);
    assert_ne!(as_text, session);
}
