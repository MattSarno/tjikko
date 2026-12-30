use axum::{
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE, SET_COOKIE},
    },
    response::Response,
};
use server::features::{accounts::start_session, time::Clock};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::pretend_neon::{PretendNeon, TRUSTED_WEBSITE};

pub async fn send(pool: &PgPool, neon: &PretendNeon, request: Request<Body>) -> Response {
    let app = server::app(
        pool.clone(),
        TRUSTED_WEBSITE.to_string(),
        neon.url.clone(),
        None,
        Clock::Real,
    );
    app.oneshot(request).await.unwrap()
}

pub async fn sign_in(pool: &PgPool, auth_provider_id: &str, email: &str) -> String {
    let session_id = start_session(pool, auth_provider_id, email).await.unwrap();
    session_id.to_cookie().value().to_string()
}

pub async fn ask_for_code(pool: &PgPool, email: &str) -> String {
    let neon = PretendNeon::start().await;
    let request = Request::post("/api/sign-in-codes")
        .header("Sec-Fetch-Site", "same-origin")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(format!(r#"{{"email":"{email}"}}"#)))
        .unwrap();
    let response = send(pool, &neon, request).await;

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
    let response = send(pool, &PretendNeon::unreachable(), request).await;

    if response.status() == StatusCode::UNAUTHORIZED {
        return None;
    }

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Some(String::from_utf8(body.to_vec()).unwrap())
}
