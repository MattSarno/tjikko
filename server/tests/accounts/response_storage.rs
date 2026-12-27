use axum::{
    body::Body,
    http::{
        Request, StatusCode,
        header::{CACHE_CONTROL, COOKIE},
    },
    response::Response,
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{browser::sign_in, pretend_neon::TRUSTED_WEBSITE};

#[sqlx::test]
async fn signed_in_email_is_never_stored(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let request = Request::get("/api/session")
        .header(COOKIE, format!("__Host-session={session}"))
        .body(Body::empty())
        .unwrap();
    let response = send(pool, request).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_never_stored(&response);
}

#[sqlx::test]
async fn refused_website_response_is_never_stored(pool: PgPool) {
    let request = Request::post("/api/session")
        .header("Sec-Fetch-Site", "cross-site")
        .body(Body::empty())
        .unwrap();
    let response = send(pool, request).await;

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_never_stored(&response);
}

#[sqlx::test]
async fn unknown_api_address_response_is_never_stored(pool: PgPool) {
    let request = Request::get("/api/unknown").body(Body::empty()).unwrap();
    let response = send(pool, request).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_never_stored(&response);
}

async fn send(pool: PgPool, request: Request<Body>) -> Response {
    let app = server::app(
        pool,
        TRUSTED_WEBSITE.to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    );
    app.oneshot(request).await.unwrap()
}

fn assert_never_stored(response: &Response) {
    let rule = response
        .headers()
        .get(CACHE_CONTROL)
        .expect("no Cache-Control header was set");
    assert_eq!(rule, "no-store");
}
