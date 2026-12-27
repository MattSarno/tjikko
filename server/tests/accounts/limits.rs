use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE, RETRY_AFTER},
    },
    response::Response,
};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use tower::ServiceExt;

use crate::{
    browser::cookie_to_send_back,
    pretend_neon::{PretendNeon, RIGHT_CODE, TRUSTED_WEBSITE},
    running_server::log_after_asking_for_code,
};

const SECOND: Duration = Duration::from_secs(1);
const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

const ADDRESS_HEADER: &str = "CF-Connecting-IP";
const NO_COOKIES: &str = "";
const WRONG_CODE: &str = "000000";

#[sqlx::test]
async fn email_gets_one_code_a_minute(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);

    let_time_pass(&pool, 20 * SECOND).await;
    let too_soon = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
    assert_must_wait(&too_soon, 40 * SECOND);
    assert_eq!(neon.emailed().len(), 1);

    let_time_pass(&pool, 40 * SECOND).await;
    assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);
}

#[sqlx::test]
async fn email_gets_ten_codes_a_day(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for _ in 1..=10 {
        assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);
        let_time_pass(&pool, HOUR).await;
    }

    let eleventh = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
    assert_must_wait(&eleventh, DAY - 10 * HOUR);

    let_time_pass(&pool, DAY - 10 * HOUR).await;
    assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);
}

#[sqlx::test]
async fn sent_code_says_when_to_ask_again(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    let sent = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;

    assert_allowed(&sent);
    assert_wait(&sent, MINUTE);
}

#[sqlx::test]
async fn last_code_of_the_day_says_to_wait_for_the_day_limit(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for _ in 1..=9 {
        ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
        let_time_pass(&pool, HOUR).await;
    }
    let tenth = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;

    assert_allowed(&tenth);
    assert_wait(&tenth, DAY - 9 * HOUR);
}

#[sqlx::test]
async fn unsent_code_says_when_to_ask_again(pool: PgPool) {
    let neon = PretendNeon::start_broken().await;
    let app = app(&pool, &neon);

    let unsent = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;

    assert_eq!(unsent.status(), StatusCode::BAD_GATEWAY);
    assert_wait(&unsent, MINUTE);
}

#[sqlx::test]
async fn auth_provider_limit_says_when_to_ask_again(pool: PgPool) {
    let neon = PretendNeon::start_limiting().await;
    let app = app(&pool, &neon);

    let limited = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;

    assert_must_wait(&limited, MINUTE);
}

#[sqlx::test]
async fn respelled_email_shares_its_limit(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
    let respelled = ask_for_code(&app, "Fern@Example.com", "192.0.2.1").await;

    assert_must_wait(&respelled, MINUTE);
}

#[sqlx::test]
async fn visitor_gets_ten_codes_an_hour(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    ask_for_ten_people(&app, "192.0.2.1").await;

    let eleventh = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
    assert_must_wait(&eleventh, HOUR);
    assert_allowed(&ask_for_code(&app, "moss@example.com", "192.0.2.2").await);

    let_time_pass(&pool, HOUR).await;
    assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);
}

#[sqlx::test]
async fn visitor_cannot_dodge_limit_within_own_ipv6_network(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    ask_for_ten_people(&app, "2001:db8:1:1::1").await;

    let same_network = ask_for_code(&app, "fern@example.com", "2001:db8:1:1:ffff::9").await;
    assert_must_wait(&same_network, HOUR);
    assert_allowed(&ask_for_code(&app, "fern@example.com", "2001:db8:1:2::1").await);
}

#[sqlx::test]
async fn neighboring_ipv6_networks_together_get_thirty_codes_an_hour(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for network in 1..=3 {
        ask_for_ten_people(&app, &format!("2001:db8:1:{network}::1")).await;
    }

    let neighbor = ask_for_code(&app, "fern@example.com", "2001:db8:1:4::1").await;
    assert_must_wait(&neighbor, HOUR);
    assert_allowed(&ask_for_code(&app, "fern@example.com", "2001:db8:2:1::1").await);

    let_time_pass(&pool, HOUR).await;
    assert_allowed(&ask_for_code(&app, "moss@example.com", "2001:db8:1:4::1").await);
}

#[sqlx::test]
async fn visitor_cannot_dodge_limit_with_made_up_header(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    ask_for_ten_people(&app, "192.0.2.1").await;

    let mut request = code_request("fern@example.com", "192.0.2.1");
    let made_up = "198.51.100.1".parse().unwrap();
    request.headers_mut().insert("X-Forwarded-For", made_up);
    assert_must_wait(&send(&app, request).await, HOUR);
}

#[sqlx::test]
async fn unidentified_visitors_share_one_limit(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    ask_for_ten_people(&app, "not an address").await;

    let other_visitor = ask_for_code(&app, "fern@example.com", "also not an address").await;
    assert_must_wait(&other_visitor, HOUR);
}

#[sqlx::test]
async fn address_header_is_not_trusted_without_setting(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = server::app(pool, TRUSTED_WEBSITE.to_string(), neon.url.clone(), None);

    ask_for_ten_people(&app, "192.0.2.1").await;

    let made_up_address = ask_for_code(&app, "fern@example.com", "192.0.2.2").await;
    assert_must_wait(&made_up_address, HOUR);
}

#[sqlx::test]
async fn everyone_together_gets_hundred_codes_an_hour(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for visitor in 1..=10 {
        ask_for_ten_people(&app, &format!("192.0.2.{visitor}")).await;
    }

    let next = ask_for_code(&app, "fern@example.com", "198.51.100.1").await;
    assert_must_wait(&next, HOUR);

    let_time_pass(&pool, HOUR).await;
    assert_allowed(&ask_for_code(&app, "fern@example.com", "198.51.100.1").await);
}

#[sqlx::test]
async fn using_up_everyones_limit_is_logged(pool: PgPool) {
    let neon = PretendNeon::start().await;
    save_code_requests(&pool, 99).await;

    let log = log_after_asking_for_code(&pool, &neon).await;

    assert!(log.contains("everyone"), "nothing was logged: {log:?}");
    assert!(!log.contains("fern@example.com"), "{log}");
}

#[sqlx::test]
async fn being_near_everyones_limit_is_not_logged(pool: PgPool) {
    let neon = PretendNeon::start().await;
    save_code_requests(&pool, 98).await;

    let log = log_after_asking_for_code(&pool, &neon).await;

    assert_eq!(log, "");
}

#[sqlx::test]
async fn impossible_email_does_not_use_up_limit(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for number in 1..=10 {
        ask_for_code(&app, &format!("{number}@"), "192.0.2.1").await;
    }

    assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);
}

#[sqlx::test]
async fn refused_request_does_not_use_up_limit(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
    let_time_pass(&pool, 50 * SECOND).await;
    let refused = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;
    assert_must_wait(&refused, 10 * SECOND);

    let_time_pass(&pool, 10 * SECOND).await;
    assert_allowed(&ask_for_code(&app, "fern@example.com", "192.0.2.1").await);
}

#[sqlx::test]
async fn simultaneous_requests_send_one_code(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    tokio::join!(
        ask_for_code(&app, "fern@example.com", "192.0.2.1"),
        ask_for_code(&app, "fern@example.com", "192.0.2.2"),
        ask_for_code(&app, "fern@example.com", "192.0.2.3"),
        ask_for_code(&app, "fern@example.com", "192.0.2.4"),
    );

    assert_eq!(neon.emailed(), ["fern@example.com"]);
}

#[sqlx::test]
async fn refused_request_does_not_wait_for_others(
    pool_options: PgPoolOptions,
    connect_options: PgConnectOptions,
) {
    let gives_up_waiting = connect_options.options([("lock_timeout", "1s")]);
    let pool = pool_options.connect_with(gives_up_waiting).await.unwrap();
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);
    ask_for_code(&app, "fern@example.com", "192.0.2.1").await;

    let mut someone_else = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE sign_in_attempts IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *someone_else)
        .await
        .unwrap();
    let refused = ask_for_code(&app, "fern@example.com", "192.0.2.1").await;

    assert_must_wait(&refused, MINUTE);
}

#[sqlx::test]
async fn past_sign_in_does_not_show_in_limit(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);
    let fern = asked_browser(&app, "fern@example.com", "192.0.2.1").await;
    try_code(&app, &fern, "fern@example.com", RIGHT_CODE, "192.0.2.1").await;
    let_time_pass(&pool, 5 * HOUR).await;

    let stranger = asked_browser(&app, "fern@example.com", "198.51.100.1").await;
    for _ in 1..=20 {
        let response = try_code(
            &app,
            &stranger,
            "fern@example.com",
            WRONG_CODE,
            "198.51.100.1",
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    let next = try_code(
        &app,
        &stranger,
        "fern@example.com",
        WRONG_CODE,
        "198.51.100.1",
    )
    .await;
    assert_must_wait(&next, DAY);
}

#[sqlx::test]
async fn email_gets_twenty_tries_a_day(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    let browser = asked_browser(&app, "fern@example.com", "192.0.2.1").await;
    for visitor in 1..=20 {
        let address = format!("192.0.2.{visitor}");
        let response = try_code(&app, &browser, "fern@example.com", WRONG_CODE, &address).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    let right_code = try_code(
        &app,
        &browser,
        "fern@example.com",
        RIGHT_CODE,
        "198.51.100.1",
    )
    .await;
    assert_must_wait(&right_code, DAY);

    let_time_pass(&pool, DAY).await;
    let browser = asked_browser(&app, "fern@example.com", "198.51.100.1").await;
    let day_later = try_code(
        &app,
        &browser,
        "fern@example.com",
        RIGHT_CODE,
        "198.51.100.1",
    )
    .await;
    assert_eq!(day_later.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn guesses_from_other_browsers_do_not_lock_email_out(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for _ in 1..=20 {
        try_code(
            &app,
            NO_COOKIES,
            "fern@example.com",
            WRONG_CODE,
            "198.51.100.1",
        )
        .await;
    }

    let fern = asked_browser(&app, "fern@example.com", "192.0.2.1").await;
    let response = try_code(&app, &fern, "fern@example.com", RIGHT_CODE, "192.0.2.1").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn guesses_after_asking_do_not_lock_email_out(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    let stranger = asked_browser(&app, "fern@example.com", "198.51.100.1").await;
    for _ in 1..=20 {
        try_code(
            &app,
            &stranger,
            "fern@example.com",
            WRONG_CODE,
            "198.51.100.1",
        )
        .await;
    }
    let_time_pass(&pool, MINUTE).await;

    let fern = asked_browser(&app, "fern@example.com", "192.0.2.1").await;
    let response = try_code(&app, &fern, "fern@example.com", RIGHT_CODE, "192.0.2.1").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn only_latest_browser_to_ask_can_try_code(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);
    let stranger = asked_browser(&app, "fern@example.com", "198.51.100.1").await;
    let_time_pass(&pool, MINUTE).await;
    let fern = asked_browser(&app, "fern@example.com", "192.0.2.1").await;

    let refused = try_code(
        &app,
        &stranger,
        "fern@example.com",
        RIGHT_CODE,
        "198.51.100.1",
    )
    .await;
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);

    let response = try_code(&app, &fern, "fern@example.com", RIGHT_CODE, "192.0.2.1").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn visitor_gets_thirty_tries_an_hour(pool: PgPool) {
    let neon = PretendNeon::start().await;
    let app = app(&pool, &neon);

    for person in 1..=30 {
        let email = format!("{person}@example.com");
        let browser = asked_browser(&app, &email, &format!("198.51.100.{person}")).await;
        let response = try_code(&app, &browser, &email, WRONG_CODE, "192.0.2.1").await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    let browser = asked_browser(&app, "fern@example.com", "192.0.2.1").await;
    let next = try_code(&app, &browser, "fern@example.com", RIGHT_CODE, "192.0.2.1").await;
    assert_must_wait(&next, HOUR);

    let_time_pass(&pool, HOUR).await;
    let browser = asked_browser(&app, "fern@example.com", "192.0.2.1").await;
    let hour_later = try_code(&app, &browser, "fern@example.com", RIGHT_CODE, "192.0.2.1").await;
    assert_eq!(hour_later.status(), StatusCode::NO_CONTENT);
}

fn app(pool: &PgPool, neon: &PretendNeon) -> Router {
    server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        neon.url.clone(),
        Some(ADDRESS_HEADER.to_string()),
    )
}

async fn let_time_pass(pool: &PgPool, time: Duration) {
    sqlx::query("UPDATE sign_in_attempts SET made_at = made_at - make_interval(secs => $1)")
        .bind(time.as_secs_f64())
        .execute(pool)
        .await
        .unwrap();
}

async fn save_code_requests(pool: &PgPool, count: i32) {
    sqlx::query(
        "INSERT INTO sign_in_attempts (action, email, visitor)
         SELECT 'ask for code', number || '@example.com', 'visitor ' || number
         FROM generate_series(1, $1) AS number",
    )
    .bind(count)
    .execute(pool)
    .await
    .unwrap();
}

async fn ask_for_ten_people(app: &Router, address: &str) {
    for person in 1..=10 {
        let email = format!(
            "{person}@{}.example.com",
            address.replace([':', '.', ' '], "-")
        );
        assert_allowed(&ask_for_code(app, &email, address).await);
    }
}

async fn ask_for_code(app: &Router, email: &str, address: &str) -> Response {
    send(app, code_request(email, address)).await
}

fn code_request(email: &str, address: &str) -> Request<Body> {
    let body = format!(r#"{{"email":"{email}"}}"#);
    request("/api/sign-in-codes", body, address)
}

async fn asked_browser(app: &Router, email: &str, address: &str) -> String {
    let asked = ask_for_code(app, email, address).await;
    assert_allowed(&asked);
    cookie_to_send_back(&asked)
}

async fn try_code(app: &Router, browser: &str, email: &str, code: &str, address: &str) -> Response {
    let body = format!(r#"{{"email":"{email}","code":"{code}"}}"#);
    let mut request = request("/api/session", body, address);
    request
        .headers_mut()
        .insert(COOKIE, browser.parse().unwrap());
    send(app, request).await
}

fn request(path: &str, body: String, address: &str) -> Request<Body> {
    Request::post(path)
        .header("Sec-Fetch-Site", "same-origin")
        .header(ADDRESS_HEADER, address)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone().oneshot(request).await.unwrap()
}

#[track_caller]
fn assert_allowed(response: &Response) {
    assert_eq!(response.status(), StatusCode::OK);
}

#[track_caller]
fn assert_must_wait(response: &Response, expected: Duration) {
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_wait(response, expected);
}

#[track_caller]
fn assert_wait(response: &Response, expected: Duration) {
    let wait = response.headers().get(RETRY_AFTER).expect("no wait given");
    let seconds: u64 = wait.to_str().unwrap().parse().unwrap();

    let longest = expected.as_secs();
    let shortest = longest - 5;
    assert!(
        (shortest..=longest).contains(&seconds),
        "told to wait {seconds}s instead of {longest}s"
    );
}
