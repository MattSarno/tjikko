use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, RETRY_AFTER},
    },
    response::Response,
};
use server::features::time::Clock;
use sqlx::PgPool;
use tower::ServiceExt;

const ADDRESS_HEADER: &str = "CF-Connecting-IP";
const FERN: &str = "192.0.2.1";
const BASIL: &str = "192.0.2.2";

#[tokio::test(start_paused = true)]
async fn visitor_gets_sixty_requests_a_minute() {
    let app = app();
    use_up_limit(&app, FERN).await;

    tokio::time::advance(Duration::from_secs(20)).await;
    let too_soon = get(&app, "/api/version", FERN).await;
    assert_must_wait(&too_soon, "40");

    tokio::time::advance(Duration::from_secs(40)).await;
    use_up_limit(&app, FERN).await;
    let too_soon_again = get(&app, "/api/version", FERN).await;
    assert_must_wait(&too_soon_again, "60");
}

#[tokio::test(start_paused = true)]
async fn limit_covers_every_endpoint() {
    let app = app();
    use_up_limit(&app, FERN).await;

    let signing_in = Request::post("/api/sign-in-codes")
        .header("Sec-Fetch-Site", "same-origin")
        .header(ADDRESS_HEADER, FERN)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"email":"fern@example.com"}"#))
        .unwrap();
    assert_must_wait(&send(&app, signing_in).await, "60");

    let unknown_page = get(&app, "/api/unknown", FERN).await;
    assert_must_wait(&unknown_page, "60");
}

#[tokio::test(start_paused = true)]
async fn each_visitor_has_their_own_limit() {
    let app = app();
    use_up_limit(&app, FERN).await;

    let someone_else = get(&app, "/api/version", BASIL).await;
    assert_eq!(someone_else.status(), StatusCode::OK);
}

#[tokio::test(start_paused = true)]
async fn one_home_network_shares_a_limit() {
    let app = app();
    use_up_limit(&app, "2001:db8:0:1::1").await;

    let same_home = get(&app, "/api/version", "2001:db8:0:1::2").await;
    assert_must_wait(&same_home, "60");

    let next_door = get(&app, "/api/version", "2001:db8:0:2::1").await;
    assert_eq!(next_door.status(), StatusCode::OK);
}

#[tokio::test(start_paused = true)]
async fn unidentified_visitors_share_one_limit() {
    let app = app();
    use_up_limit(&app, "not an address").await;

    let also_unidentified = get(&app, "/api/version", "also not an address").await;
    assert_must_wait(&also_unidentified, "60");
}

#[tokio::test(start_paused = true)]
async fn health_check_is_never_limited() {
    let app = app();
    use_up_limit(&app, FERN).await;

    let health = get(&app, "/health", FERN).await;
    assert_eq!(health.status(), StatusCode::OK);
}

fn app() -> Router {
    let unreachable_database = PgPool::connect_lazy("postgres://localhost:1/unused").unwrap();

    server::app(
        unreachable_database,
        "http://localhost:5173".to_string(),
        "http://localhost:1/unused".to_string(),
        Some(ADDRESS_HEADER.to_string()),
        Clock::Real,
    )
}

async fn use_up_limit(app: &Router, address: &str) {
    for _ in 1..=60 {
        let allowed = get(app, "/api/version", address).await;
        assert_eq!(allowed.status(), StatusCode::OK);
    }
}

async fn get(app: &Router, path: &str, address: &str) -> Response {
    let request = Request::get(path)
        .header(ADDRESS_HEADER, address)
        .body(Body::empty())
        .unwrap();

    send(app, request).await
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone().oneshot(request).await.unwrap()
}

#[track_caller]
fn assert_must_wait(response: &Response, seconds: &str) {
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(response.headers()[RETRY_AFTER], seconds);
}
