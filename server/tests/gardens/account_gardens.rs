use axum::{
    Json,
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE},
    },
    response::Response,
};
use serde::Deserialize;
use server::features::accounts::start_session;
use sqlx::PgPool;
use tower::ServiceExt;

const BACKYARD: &str = r#"{
    "name": "Backyard",
    "growingSeason": { "start": "10-01", "end": "04-05" },
    "today": "2026-12-27"
}"#;

const PATIO: &str = r#"{
    "name": "Patio",
    "growingSeason": { "start": "05-15", "end": "10-01" },
    "today": "2026-12-27"
}"#;

const NAMELESS: &str = r#"{
    "name": "",
    "growingSeason": { "start": "10-01", "end": "04-05" },
    "today": "2026-12-27"
}"#;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Garden {
    id: Option<i64>,
    name: String,
    growing_season: Dates,
    seasons: Vec<Dates>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Dates {
    start: String,
    end: String,
}

#[sqlx::test]
async fn garden_is_saved_to_account(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;

    let created = created(create_garden(&pool, &fern, BACKYARD).await).await;
    assert!(created.id.is_some(), "the garden has no ID");

    let gardens = gardens(&pool, &fern).await;
    assert_eq!(gardens, [created]);
    assert_eq!(gardens[0].name, "Backyard");
    assert_eq!(gardens[0].growing_season, dates("10-01", "04-05"));
    assert_eq!(gardens[0].seasons, [dates("2026-10-01", "2027-04-05")]);
}

#[sqlx::test]
async fn garden_shows_on_every_device(pool: PgPool) {
    let laptop = sign_in(&pool, "fern").await;
    let phone = sign_in(&pool, "fern").await;

    let created = created(create_garden(&pool, &laptop, BACKYARD).await).await;

    assert_eq!(gardens(&pool, &phone).await, [created]);
}

#[sqlx::test]
async fn garden_is_private(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let basil = sign_in(&pool, "basil").await;

    let patio = created(create_garden(&pool, &basil, PATIO).await).await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;

    assert_eq!(gardens(&pool, &basil).await, [patio]);
    assert_eq!(gardens(&pool, &fern).await, [backyard]);
}

#[sqlx::test]
async fn signed_out_gardener_cannot_see_gardens(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    create_garden(&pool, &fern, BACKYARD).await;
    sign_out(&pool, &fern).await;

    let response = get_gardens(&pool, &fern).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn garden_is_not_saved_after_sign_in_ends(pool: PgPool) {
    let ended = sign_in(&pool, "fern").await;
    sign_out(&pool, &ended).await;

    let garden = created(create_garden(&pool, &ended, BACKYARD).await).await;
    assert_eq!(garden.id, None);

    let fern = sign_in(&pool, "fern").await;
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn refused_garden_is_not_saved(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;

    let response = create_garden(&pool, &fern, NAMELESS).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn failed_sign_in_check_is_reported(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    pool.close().await;

    let response = create_garden(&pool, &fern, BACKYARD).await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[sqlx::test]
async fn garden_is_never_saved_without_its_season(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    break_table(&pool, "seasons").await;

    let response = create_garden(&pool, &fern, BACKYARD).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let saved: i64 = sqlx::query_scalar("SELECT count(*) FROM gardens")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(saved, 0);
}

#[sqlx::test]
async fn failed_load_is_reported(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    break_table(&pool, "gardens").await;

    let response = get_gardens(&pool, &fern).await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

async fn sign_in(pool: &PgPool, gardener: &str) -> String {
    let email = format!("{gardener}@example.com");
    let session_id = start_session(pool, gardener, &email).await.unwrap();

    format!("__Host-session={}", session_id.to_cookie().value())
}

async fn sign_out(pool: &PgPool, cookie: &str) {
    let request = Request::delete("/api/session")
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    let response = send(pool, request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

async fn break_table(pool: &PgPool, table: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP TABLE IF EXISTS {table} CASCADE"
    )))
    .execute(pool)
    .await
    .unwrap();
}

async fn create_garden(pool: &PgPool, cookie: &str, garden: &'static str) -> Response {
    let request = Request::post("/api/gardens")
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(garden))
        .unwrap();

    send(pool, request).await
}

async fn get_gardens(pool: &PgPool, cookie: &str) -> Response {
    let request = Request::get("/api/gardens")
        .header(COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    send(pool, request).await
}

async fn send(pool: &PgPool, request: Request<Body>) -> Response {
    let app = server::app(
        pool.clone(),
        "http://localhost:5173".to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    );

    app.oneshot(request).await.unwrap()
}

async fn created(response: Response) -> Garden {
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

async fn gardens(pool: &PgPool, cookie: &str) -> Vec<Garden> {
    let response = get_gardens(pool, cookie).await;
    assert_eq!(response.status(), StatusCode::OK, "gardens did not load");

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

fn dates(start: &str, end: &str) -> Dates {
    Dates {
        start: start.to_string(),
        end: end.to_string(),
    }
}
