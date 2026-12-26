use axum::{
    body::Body,
    http::{
        Request, StatusCode,
        header::{COOKIE, SET_COOKIE},
    },
    response::Response,
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    browser::{email_shown, sign_in},
    pretend_neon::TRUSTED_WEBSITE,
};

#[sqlx::test]
async fn signed_out_session_stops_working(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let response = sign_out(&pool, &session, "same-origin").await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(email_shown(&pool, &session).await, None);
}

#[sqlx::test]
async fn signing_out_keeps_other_devices_signed_in(pool: PgPool) {
    let laptop = sign_in(&pool, "fern-id", "fern@example.com").await;
    let phone = sign_in(&pool, "fern-id", "fern@example.com").await;

    sign_out(&pool, &laptop, "same-origin").await;

    let on_laptop = email_shown(&pool, &laptop).await;
    let on_phone = email_shown(&pool, &phone).await;
    assert_eq!(on_laptop, None);
    assert_eq!(on_phone.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn signing_out_removes_cookie(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let response = sign_out(&pool, &session, "same-origin").await;

    let cookie = response
        .headers()
        .get(SET_COOKIE)
        .expect("the cookie was left alone");
    let parts: Vec<&str> = cookie.to_str().unwrap().split("; ").collect();
    for part in ["__Host-session=", "Max-Age=0", "Path=/", "Secure"] {
        assert!(parts.contains(&part), "{part} is missing from {parts:?}");
    }
}

#[sqlx::test]
async fn signing_out_twice_is_fine(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    sign_out(&pool, &session, "same-origin").await;
    let response = sign_out(&pool, &session, "same-origin").await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn failed_sign_out_is_reported(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;
    pool.close().await;

    let response = sign_out(&pool, &session, "same-origin").await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(response.headers().get(SET_COOKIE), None);
}

#[sqlx::test]
async fn other_website_cannot_sign_out(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let response = sign_out(&pool, &session, "cross-site").await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let email = email_shown(&pool, &session).await;
    assert_eq!(email.as_deref(), Some("fern@example.com"));
}

async fn sign_out(pool: &PgPool, session_id: &str, sent_from: &str) -> Response {
    let request = Request::delete("/api/session")
        .header("Sec-Fetch-Site", sent_from)
        .header(COOKIE, format!("__Host-session={session_id}"))
        .body(Body::empty())
        .unwrap();
    let app = server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    );

    app.oneshot(request).await.unwrap()
}
