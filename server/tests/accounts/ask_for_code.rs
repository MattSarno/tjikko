use axum::{
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, HOST, ORIGIN, SET_COOKIE},
    },
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    browser::sign_in,
    pretend_neon::{PretendNeon, RIGHT_CODE, TRUSTED_WEBSITE},
};

#[sqlx::test]
async fn asking_for_code_emails_it(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let status = ask_for_code(&pool, &neon, "fern@example.com").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(neon.emailed(), ["fern@example.com"]);
}

#[sqlx::test]
async fn asking_for_code_says_how_long_it_is(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone(), None);
    let response = app.oneshot(code_request("fern@example.com")).await.unwrap();

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let right_length = RIGHT_CODE.len();
    assert_eq!(body, format!(r#"{{"codeLength":{right_length}}}"#));
}

#[sqlx::test]
async fn cookie_from_asking_is_locked_down(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone(), None);
    let response = app.oneshot(code_request("fern@example.com")).await.unwrap();

    let cookie = response
        .headers()
        .get(SET_COOKIE)
        .expect("no cookie was set");
    let cookie = cookie.to_str().unwrap();
    assert!(cookie.starts_with("__Host-"), "{cookie}");
    for rule in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
        assert!(
            cookie.split("; ").any(|set| set == rule),
            "{rule} is missing from {cookie}"
        );
    }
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
    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone(), None);
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn older_browser_can_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let status = ask_from_older_browser(pool, &neon, "http://localhost:5173").await;

    assert_eq!(status, StatusCode::OK);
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
async fn disguised_website_in_older_browser_cannot_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    for website in [
        "null",
        "http://localhost:5173.evil.example",
        "http://localhost:51730",
        "http://evil-localhost:5173",
        "https://localhost:5173",
    ] {
        let status = ask_from_older_browser(pool.clone(), &neon, website).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "for {website}");
    }

    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn unsent_code_is_reported(pool: PgPool) {
    let neon = PretendNeon::start_broken().await;

    let status = ask_for_code(&pool, &neon, "fern@example.com").await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
}

#[sqlx::test]
async fn auth_provider_limit_is_reported_as_too_many_requests(pool: PgPool) {
    let neon = PretendNeon::start_limiting().await;

    let status = ask_for_code(&pool, &neon, "fern@example.com").await;

    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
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

#[sqlx::test]
async fn related_website_cannot_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let headers = [
        ("Host", "localhost:5173"),
        ("Origin", "http://blog.localhost:5173"),
        ("Sec-Fetch-Site", "same-site"),
    ];
    let status = ask_with_headers(pool, &neon, &headers).await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn request_hiding_its_website_cannot_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let status = ask_with_headers(pool, &neon, &[("Host", "localhost:5173")]).await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn website_posing_as_our_host_cannot_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let headers = [
        ("Host", "evil.example:8080"),
        ("Origin", "http://evil.example:8080"),
    ];
    let status = ask_with_headers(pool, &neon, &headers).await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn older_browser_behind_proxy_can_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let headers = [
        ("Host", "localhost:8080"),
        ("Origin", "http://localhost:5173"),
    ];
    let status = ask_with_headers(pool, &neon, &headers).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(neon.emailed(), ["fern@example.com"]);
}

#[sqlx::test]
async fn redirected_code_request_goes_nowhere(pool: PgPool) {
    let other = PretendNeon::start().await;
    let neon = PretendNeon::start_redirecting_to(&other).await;

    let status = ask_for_code(&pool, &neon, "fern@example.com").await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(other.emailed().is_empty());
}

#[sqlx::test]
async fn impossible_email_is_refused_before_auth_provider(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let too_long = format!("{}@example.com", "a".repeat(243));

    for email in ["", "fern", &too_long] {
        let status = ask_for_code(&pool, &neon, email).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "for {email:?}");
    }

    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn incomplete_email_is_refused_before_auth_provider(pool: PgPool) {
    let neon = PretendNeon::start().await;

    for email in [
        "fern@",
        "@example.com",
        "fern@example",
        "fern@.com",
        "fern@example.",
        "fern@@example.com",
        "fern smith@example.com",
        "fern@exam ple.com",
    ] {
        let status = ask_for_code(&pool, &neon, email).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "for {email:?}");
    }

    assert!(neon.emailed().is_empty());
}

#[sqlx::test]
async fn unusual_email_can_still_ask_for_code(pool: PgPool) {
    let neon = PretendNeon::start().await;

    for email in [
        "fern+garden@example.com",
        "o'fern@example.com",
        "f@garden.example.co.uk",
        "fern_1@xn--bcher-kva.example",
    ] {
        let status = ask_for_code(&pool, &neon, email).await;
        assert_eq!(status, StatusCode::OK, "for {email:?}");
    }
}

async fn ask_for_code(pool: &PgPool, neon: &PretendNeon, email: &str) -> StatusCode {
    let app = server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        neon.url.clone(),
        None,
    );

    app.oneshot(code_request(email)).await.unwrap().status()
}

fn code_request(email: &str) -> Request<Body> {
    Request::post("/api/sign-in-codes")
        .header(HOST, "localhost:5173")
        .header(ORIGIN, "http://localhost:5173")
        .header("Sec-Fetch-Site", "same-origin")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(format!(r#"{{"email":"{email}"}}"#)))
        .unwrap()
}

async fn ask_from_older_browser(pool: PgPool, neon: &PretendNeon, website: &str) -> StatusCode {
    let request = Request::post("/api/sign-in-codes")
        .header(HOST, "localhost:5173")
        .header(ORIGIN, website)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"email":"fern@example.com"}"#))
        .unwrap();
    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone(), None);

    app.oneshot(request).await.unwrap().status()
}

async fn ask_with_headers(
    pool: PgPool,
    neon: &PretendNeon,
    headers: &[(&str, &str)],
) -> StatusCode {
    let mut request = Request::post("/api/sign-in-codes").header(CONTENT_TYPE, "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }

    let body = Body::from(r#"{"email":"fern@example.com"}"#);
    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone(), None);

    app.oneshot(request.body(body).unwrap())
        .await
        .unwrap()
        .status()
}
