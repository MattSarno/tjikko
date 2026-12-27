use axum::{
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE, SET_COOKIE},
    },
    response::Response,
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    browser::{ask_for_code, email_shown, sign_in},
    pretend_neon::{
        CODE_WITH_TOO_MANY_TRIES, EXPIRED_CODE, PretendNeon, RIGHT_CODE, TRUSTED_WEBSITE,
    },
    running_server::{log_after_asking_for_code, log_after_signing_in},
};

const NO_COOKIES: &str = "";

#[sqlx::test]
async fn right_code_signs_in(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let session = session_id(&response);
    let email = email_shown(&pool, &session).await;
    assert_eq!(email.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn signing_in_with_new_email_keeps_same_account(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let earlier_session = sign_in(&pool, "fern-id", "fern@old.example.com").await;

    sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    let email = email_shown(&pool, &earlier_session).await;
    assert_eq!(email.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn session_cookie_is_locked_down(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    let cookie = session_cookie(&response).expect("no session cookie was set");
    let rules: Vec<&str> = cookie.split("; ").skip(1).collect();
    for rule in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/"] {
        assert!(rules.contains(&rule), "{rule} is missing from {rules:?}");
    }
}

#[sqlx::test]
async fn session_cookie_has_no_unexpected_rules(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    let cookie = session_cookie(&response).expect("no session cookie was set");
    let mut rules: Vec<&str> = cookie
        .split("; ")
        .skip(1)
        .map(|rule| rule.split('=').next().unwrap())
        .collect();
    rules.sort();
    assert_eq!(rules, ["HttpOnly", "Max-Age", "Path", "SameSite", "Secure"]);
}

#[sqlx::test]
async fn browser_keeps_session_for_a_year(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    let cookie = session_cookie(&response).expect("no session cookie was set");
    let a_year = format!("Max-Age={}", 365 * 24 * 60 * 60);
    assert!(cookie.split("; ").any(|rule| rule == a_year), "{cookie}");
}

#[sqlx::test]
async fn wrong_code_does_not_sign_in(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, "000000").await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn expired_code_does_not_sign_in(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, EXPIRED_CODE).await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn code_with_too_many_tries_does_not_sign_in(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, CODE_WITH_TOO_MANY_TRIES).await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn bad_code_creates_no_account(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let asked = ask_for_code(&pool, "fern@example.com").await;
    for code in ["000000", EXPIRED_CODE, CODE_WITH_TOO_MANY_TRIES] {
        try_code(&pool, &neon, code, &asked).await;
    }

    let accounts: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(accounts, 0);
}

#[sqlx::test]
async fn wrong_code_says_it_is_wrong(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, "000000").await;

    assert_reason(response, "wrong").await;
}

#[sqlx::test]
async fn expired_code_says_it_expired(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, EXPIRED_CODE).await;

    assert_reason(response, "expired").await;
}

#[sqlx::test]
async fn code_with_too_many_tries_says_so(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let response = sign_in_with_code(&pool, &neon, CODE_WITH_TOO_MANY_TRIES).await;

    assert_reason(response, "too-many-tries").await;
}

#[sqlx::test]
async fn broken_auth_provider_does_not_sign_in(pool: PgPool) {
    let neon = PretendNeon::start_broken().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    assert_not_signed_in(&response, StatusCode::BAD_GATEWAY);
}

#[sqlx::test]
async fn unexpected_auth_provider_response_does_not_sign_in(pool: PgPool) {
    let neon = PretendNeon::start_with_unexpected_responses().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    assert_not_signed_in(&response, StatusCode::BAD_GATEWAY);
}

#[sqlx::test]
async fn used_code_does_not_sign_in_again(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let asked = ask_for_code(&pool, "fern@example.com").await;
    try_code(&pool, &neon, RIGHT_CODE, &asked).await;
    let response = try_code(&pool, &neon, RIGHT_CODE, &asked).await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn distrusting_auth_provider_is_not_reported_as_bad_code(pool: PgPool) {
    let neon = PretendNeon::start_distrusting_server().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    assert_not_signed_in(&response, StatusCode::BAD_GATEWAY);
}

#[sqlx::test]
async fn auth_provider_limit_is_reported_as_too_many_tries(pool: PgPool) {
    let neon = PretendNeon::start_limiting().await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    assert_not_signed_in(&response, StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test]
async fn signing_in_replaces_existing_session_id(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let planted = sign_in(&pool, "attacker-id", "attacker@example.com").await;

    let asked = ask_for_code(&pool, "fern@example.com").await;
    let cookies = format!("__Host-session={planted}; {asked}");
    let response = try_code(&pool, &neon, RIGHT_CODE, &cookies).await;

    assert_ne!(session_id(&response), planted);
    let shown_to_attacker = email_shown(&pool, &planted).await;
    assert_ne!(shown_to_attacker.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn signing_in_again_ends_previous_session(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let previous = sign_in(&pool, "fern-id", "fern@example.com").await;

    let asked = ask_for_code(&pool, "fern@example.com").await;
    let cookies = format!("__Host-session={previous}; {asked}");
    try_code(&pool, &neon, RIGHT_CODE, &cookies).await;

    assert_eq!(email_shown(&pool, &previous).await, None);
}

#[sqlx::test]
async fn other_website_cannot_sign_in(pool: PgPool) {
    let neon = PretendNeon::start().await;

    let asked = ask_for_code(&pool, "fern@example.com").await;
    let request = sign_in_request(RIGHT_CODE, "cross-site", &asked);
    let response = send(&pool, &neon, request).await;

    assert_not_signed_in(&response, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn redirected_code_does_not_sign_in(pool: PgPool) {
    let other = PretendNeon::start().await;
    let neon = PretendNeon::start_redirecting_to(&other).await;

    let response = sign_in_with_code(&pool, &neon, RIGHT_CODE).await;

    assert_not_signed_in(&response, StatusCode::BAD_GATEWAY);
    assert!(other.signed_in().is_empty());
}

#[sqlx::test]
async fn code_only_works_in_browser_that_asked(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let browser = ask_for_code(&pool, "fern@example.com").await;

    let elsewhere = try_code(&pool, &neon, RIGHT_CODE, NO_COOKIES).await;
    assert_not_signed_in(&elsewhere, StatusCode::UNAUTHORIZED);
    assert_reason(elsewhere, "expired").await;

    let response = try_code(&pool, &neon, RIGHT_CODE, &browser).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn asking_for_own_code_does_not_allow_trying_someone_elses(pool: PgPool) {
    let neon = PretendNeon::start().await;
    ask_for_code(&pool, "fern@example.com").await;
    let stranger = ask_for_code(&pool, "stranger@example.com").await;

    let response = try_code(&pool, &neon, RIGHT_CODE, &stranger).await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn guess_from_another_browser_is_refused_before_auth_provider(pool: PgPool) {
    let broken = PretendNeon::start_broken().await;
    ask_for_code(&pool, "fern@example.com").await;

    let response = try_code(&pool, &broken, "000000", NO_COOKIES).await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn fifth_try_at_code_can_sign_in(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let browser = ask_for_code(&pool, "fern@example.com").await;
    for _ in 1..=4 {
        try_code(&pool, &neon, "000000", &browser).await;
    }

    let fifth = try_code(&pool, &neon, RIGHT_CODE, &browser).await;

    assert_eq!(fifth.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn sixth_try_at_code_is_refused(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let browser = ask_for_code(&pool, "fern@example.com").await;
    for _ in 1..=5 {
        try_code(&pool, &neon, "000000", &browser).await;
    }

    let sixth = try_code(&pool, &neon, RIGHT_CODE, &browser).await;

    assert_not_signed_in(&sixth, StatusCode::UNAUTHORIZED);
    assert_reason(sixth, "too-many-tries").await;
}

#[sqlx::test]
async fn code_stops_working_after_fifteen_minutes(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let browser = ask_for_code(&pool, "fern@example.com").await;
    sqlx::query("UPDATE code_requests SET asked_at = asked_at - interval '15 minutes'")
        .execute(&pool)
        .await
        .unwrap();

    let response = try_code(&pool, &neon, RIGHT_CODE, &browser).await;

    assert_not_signed_in(&response, StatusCode::UNAUTHORIZED);
    assert_reason(response, "expired").await;
}

#[sqlx::test]
async fn malformed_code_is_refused_before_auth_provider(pool: PgPool) {
    let broken = PretendNeon::start_broken().await;

    let asked = ask_for_code(&pool, "fern@example.com").await;
    for code in ["", "12345", "1234567", "12345a", "１２３４５６"] {
        let response = try_code(&pool, &broken, code, &asked).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "for {code:?}");
    }
}

#[sqlx::test]
async fn impossible_email_cannot_sign_in(pool: PgPool) {
    let broken = PretendNeon::start_broken().await;

    let mut request = sign_in_request(RIGHT_CODE, "same-origin", NO_COOKIES);
    *request.body_mut() = Body::from(r#"{"email":"fern","code":"123456"}"#);
    let response = send(&pool, &broken, request).await;

    assert_not_signed_in(&response, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn unreadable_refusal_keeps_email_and_code_out_of_log(pool: PgPool) {
    let body = r#""fern@example.com 123456""#;
    let neon = PretendNeon::start_always_responding(StatusCode::BAD_REQUEST, body).await;

    assert_problem_logged_safely(&log_after_signing_in(&pool, &neon).await);
}

#[sqlx::test]
async fn unreadable_success_keeps_email_and_code_out_of_log(pool: PgPool) {
    let body = r#""fern@example.com 123456""#;
    let neon = PretendNeon::start_always_responding(StatusCode::OK, body).await;

    assert_problem_logged_safely(&log_after_signing_in(&pool, &neon).await);
}

#[sqlx::test]
async fn refusal_reason_cannot_put_private_details_or_fake_lines_in_log(pool: PgPool) {
    let body = r#"{"code":"fern@example.com 123456\nfake line"}"#;
    let neon = PretendNeon::start_always_responding(StatusCode::BAD_REQUEST, body).await;

    let log = log_after_signing_in(&pool, &neon).await;

    assert_problem_logged_safely(&log);
    assert!(!log.lines().any(|line| line.starts_with("fake line")));
}

#[sqlx::test]
async fn failing_to_send_code_keeps_auth_provider_address_out_of_log(pool: PgPool) {
    let neon = PretendNeon::unreachable();

    let log = log_after_asking_for_code(&pool, &neon).await;

    assert_address_not_logged(&log);
}

#[sqlx::test]
async fn failing_to_check_code_keeps_auth_provider_address_out_of_log(pool: PgPool) {
    let neon = PretendNeon::unreachable();

    let log = log_after_signing_in(&pool, &neon).await;

    assert_address_not_logged(&log);
}

async fn sign_in_with_code(pool: &PgPool, neon: &PretendNeon, code: &str) -> Response {
    let asked = ask_for_code(pool, "fern@example.com").await;
    try_code(pool, neon, code, &asked).await
}

async fn try_code(pool: &PgPool, neon: &PretendNeon, code: &str, cookies: &str) -> Response {
    send(pool, neon, sign_in_request(code, "same-origin", cookies)).await
}

fn sign_in_request(code: &str, sent_from: &str, cookies: &str) -> Request<Body> {
    let body = format!(r#"{{"email":"fern@example.com","code":"{code}"}}"#);

    Request::post("/api/session")
        .header("Sec-Fetch-Site", sent_from)
        .header(CONTENT_TYPE, "application/json")
        .header(COOKIE, cookies)
        .body(Body::from(body))
        .unwrap()
}

async fn send(pool: &PgPool, neon: &PretendNeon, request: Request<Body>) -> Response {
    let app = server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        neon.url.clone(),
        None,
    );
    app.oneshot(request).await.unwrap()
}

fn session_cookie(response: &Response) -> Option<&str> {
    let cookie = response.headers().get(SET_COOKIE)?;
    Some(cookie.to_str().unwrap())
}

fn session_id(response: &Response) -> String {
    let cookie = session_cookie(response).expect("no session cookie was set");
    let (name_and_id, _rules) = cookie.split_once("; ").unwrap();
    let id = name_and_id.strip_prefix("__Host-session=").unwrap();
    id.to_string()
}

async fn assert_reason(response: Response, reason: &str) {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert_eq!(body, format!(r#"{{"reason":"{reason}"}}"#));
}

fn assert_not_signed_in(response: &Response, status: StatusCode) {
    assert_eq!(response.status(), status);
    assert_eq!(session_cookie(response), None);
}

fn assert_address_not_logged(log: &str) {
    assert!(log.contains("sign-in code"), "no problem was logged: {log}");
    assert!(!log.contains("localhost"), "{log}");
}

fn assert_problem_logged_safely(log: &str) {
    assert!(log.contains("sign-in code"), "no problem was logged: {log}");
    assert!(!log.contains("fern@example.com"), "{log}");
    assert!(!log.contains(RIGHT_CODE), "{log}");
}
