use axum::{
    body::Body,
    http::{Request, StatusCode, header::COOKIE},
    response::Response,
};
use server::features::{accounts::start_session, time::Clock};
use sqlx::PgPool;
use tower::ServiceExt;

const USUAL_DATE: &str = "2026-12-27";
const NOON: u64 = 12;

pub async fn sign_in(pool: &PgPool, gardener: &str) -> String {
    let email = format!("{gardener}@example.com");
    let session_id = start_session(pool, gardener, &email).await.unwrap();

    format!("__Host-session={}", session_id.to_cookie().value())
}

pub async fn sign_out(pool: &PgPool, cookie: &str) {
    let request = Request::delete("/api/session")
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    let response = send(pool, request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

pub async fn send(pool: &PgPool, request: Request<Body>) -> Response {
    send_on(USUAL_DATE, pool, request).await
}

pub async fn send_on(server_date: &str, pool: &PgPool, request: Request<Body>) -> Response {
    send_at(server_clock(server_date), pool, request).await
}

pub async fn send_at(clock: Clock, pool: &PgPool, request: Request<Body>) -> Response {
    let app = server::app(
        pool.clone(),
        "http://localhost:5173".to_string(),
        "http://localhost:1/unused".to_string(),
        None,
        clock,
    );

    app.oneshot(request).await.unwrap()
}

pub fn server_clock(date: &str) -> Clock {
    Clock::stopped_at(date, NOON).unwrap()
}

pub async fn break_table(pool: &PgPool, table: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP TABLE IF EXISTS {table} CASCADE"
    )))
    .execute(pool)
    .await
    .unwrap();
}
