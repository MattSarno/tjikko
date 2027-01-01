use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use server::features::time::Clock;
use sqlx::PgPool;
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_ok() {
    let pool = PgPool::connect_lazy("postgres://localhost:1/unused").unwrap();
    let response = server::app(
        pool,
        "http://localhost:5173".to_string(),
        "http://localhost:1/unused".to_string(),
        None,
        Clock::Real,
    )
    .oneshot(Request::get("/health").body(Body::empty()).unwrap())
    .await
    .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(&body[..], b"ok");
}
