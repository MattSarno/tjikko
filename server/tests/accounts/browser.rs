use axum::{
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE, SET_COOKIE},
    },
    response::Response,
};
use server::features::accounts::start_session;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::pretend_neon::{PretendNeon, TRUSTED_WEBSITE};

pub async fn sign_in(pool: &PgPool, auth_provider_id: &str, email: &str) -> String {
    let session_id = start_session(pool, auth_provider_id, email).await.unwrap();
    session_id.as_str().to_string()
}

pub async fn ask_for_code(pool: &PgPool, email: &str) -> String {
    let neon = PretendNeon::start().await;
    let request = Request::post("/api/sign-in-codes")
        .header("Sec-Fetch-Site", "same-origin")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(format!(r#"{{"email":"{email}"}}"#)))
        .unwrap();
    let app = server::app(pool.clone(), TRUSTED_WEBSITE.to_string(), neon.url, None);
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    cookie_to_send_back(&response)
}

pub fn cookie_to_send_back(response: &Response) -> String {
    let Some(cookie) = response.headers().get(SET_COOKIE) else {
        return String::new();
    };

    let (name_and_value, _rules) = cookie.to_str().unwrap().split_once("; ").unwrap();
    name_and_value.to_string()
}

pub async fn email_shown(pool: &PgPool, session_id: &str) -> Option<String> {
    let request = Request::get("/api/session")
        .header(COOKIE, format!("__Host-session={session_id}"))
        .body(Body::empty())
        .unwrap();
    let response = server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    )
    .oneshot(request)
    .await
    .unwrap();

    if response.status() == StatusCode::UNAUTHORIZED {
        return None;
    }

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Some(String::from_utf8(body.to_vec()).unwrap())
}
