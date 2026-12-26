use axum::{
    body::Body,
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, HOST, ORIGIN},
    },
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    browser::sign_in,
    pretend_neon::{PretendNeon, TRUSTED_WEBSITE},
};

#[sqlx::test]
async fn asking_for_code_emails_it(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let status = ask_for_code(&pool, &neon, "fern@example.com").await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(neon.emailed(), ["fern@example.com"]);
}

#[sqlx::test]
async fn other_website_cannot_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let request = Request::post("/api/sign-in-codes")
        .header(HOST, "localhost:5173")
        .header(ORIGIN, "https://evil.example")
        .header("Sec-Fetch-Site", "cross-site")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"email":"fern@example.com"}"#))
        .unwrap();
    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone());
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn older_browser_can_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let status = ask_from_older_browser(pool, &neon, "http://localhost:5173").await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(neon.emailed(), ["fern@example.com"]);
}

#[sqlx::test]
async fn other_website_in_older_browser_cannot_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let status = ask_from_older_browser(pool, &neon, "https://evil.example").await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn unsent_code_is_reported(pool: PgPool) {
    let neon = PretendNeon::start_broken().await;

    let status = ask_for_code(&pool, &neon, "fern@example.com").await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
}

#[sqlx::test]
async fn asking_for_code_hides_who_has_account(pool: PgPool) {
    let neon = PretendNeon::start().await;
    sign_in(&pool, "fern-id", "fern@example.com").await;

    let with_account = ask_for_code(&pool, &neon, "fern@example.com").await;
    let without_account = ask_for_code(&pool, &neon, "moss@example.com").await;

    assert_eq!(with_account, without_account);
    assert_eq!(neon.emailed(), ["fern@example.com", "moss@example.com"]);
}

async fn ask_for_code(pool: &PgPool, neon: &PretendNeon, email: &str) -> StatusCode {
    let request = Request::post("/api/sign-in-codes")
        .header(HOST, "localhost:5173")
        .header(ORIGIN, "http://localhost:5173")
        .header("Sec-Fetch-Site", "same-origin")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(format!(r#"{{"email":"{email}"}}"#)))
        .unwrap();
    let app = server::app(pool.clone(), TRUSTED_WEBSITE.to_string(), neon.url.clone());

    app.oneshot(request).await.unwrap().status()
}

async fn ask_from_older_browser(pool: PgPool, neon: &PretendNeon, website: &str) -> StatusCode {
    let request = Request::post("/api/sign-in-codes")
        .header(HOST, "localhost:5173")
        .header(ORIGIN, website)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"email":"fern@example.com"}"#))
        .unwrap();
    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone());

    app.oneshot(request).await.unwrap().status()
}
