use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{StatusCode, Uri, header::ORIGIN},
    middleware::{Next, from_fn},
    response::{IntoResponse, Redirect, Response},
    routing::post,
};
use tokio::net::TcpListener;

pub const TRUSTED_WEBSITE: &str = "http://localhost:5173";
pub const RIGHT_CODE: &str = "123456";
pub const EXPIRED_CODE: &str = "222222";
pub const CODE_WITH_TOO_MANY_TRIES: &str = "333333";

pub struct PretendNeon {
    pub url: String,
    history: History,
}

#[derive(Clone, Default)]
struct History {
    emailed: Arc<Mutex<Vec<String>>>,
    signed_in: Arc<Mutex<Vec<String>>>,
}

impl PretendNeon {
    pub async fn start() -> Self {
        let history = History::default();
        let router = Router::new()
            .route(
                "/neondb/auth/email-otp/send-verification-otp",
                post(send_code),
            )
            .route("/neondb/auth/sign-in/email-otp", post(check_code))
            .layer(from_fn(require_trusted_origin))
            .with_state(history.clone());

        Self {
            url: serve(router).await,
            history,
        }
    }

    pub async fn start_broken() -> Self {
        Self::start_always_responding(StatusCode::INTERNAL_SERVER_ERROR, "").await
    }

    pub fn unreachable() -> Self {
        Self {
            url: "http://localhost:1/neondb/auth".to_string(),
            history: History::default(),
        }
    }

    pub async fn start_with_unexpected_responses() -> Self {
        Self::start_always_responding(StatusCode::OK, r#"{"unexpected":true}"#).await
    }

    pub async fn start_distrusting_server() -> Self {
        Self::start_always_responding(StatusCode::FORBIDDEN, r#"{"code":"INVALID_ORIGIN"}"#).await
    }

    pub async fn start_limiting() -> Self {
        Self::start_always_responding(StatusCode::TOO_MANY_REQUESTS, "").await
    }

    pub async fn start_redirecting_to(other: &PretendNeon) -> Self {
        let other_host = other.url.strip_suffix("/neondb/auth").unwrap().to_string();
        let router = Router::new().fallback(move |uri: Uri| async move {
            Redirect::temporary(&format!("{other_host}{}", uri.path()))
        });

        Self {
            url: serve(router).await,
            history: History::default(),
        }
    }

    pub async fn start_always_responding(status: StatusCode, body: &'static str) -> Self {
        let router = Router::new().fallback(move || async move { (status, body) });

        Self {
            url: serve(router).await,
            history: History::default(),
        }
    }

    pub fn emailed(&self) -> Vec<String> {
        self.history.emailed.lock().unwrap().clone()
    }

    pub fn signed_in(&self) -> Vec<String> {
        self.history.signed_in.lock().unwrap().clone()
    }
}

async fn serve(router: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await });

    format!("http://{address}/neondb/auth")
}

async fn require_trusted_origin(request: Request, next: Next) -> Response {
    match request.headers().get(ORIGIN) {
        Some(origin) if origin == TRUSTED_WEBSITE => next.run(request).await,
        Some(_) => refuse(StatusCode::FORBIDDEN, "INVALID_ORIGIN"),
        None => refuse(StatusCode::FORBIDDEN, "MISSING_OR_NULL_ORIGIN"),
    }
}

async fn send_code(
    State(history): State<History>,
    Json(body): Json<HashMap<String, String>>,
) -> Result<&'static str, StatusCode> {
    if body.get("type").map(String::as_str) != Some("sign-in") {
        return Err(StatusCode::BAD_REQUEST);
    }

    let email = body.get("email").ok_or(StatusCode::BAD_REQUEST)?;
    history.emailed.lock().unwrap().push(email.clone());

    Ok(r#"{"success":true}"#)
}

async fn check_code(
    State(history): State<History>,
    Json(body): Json<HashMap<String, String>>,
) -> Response {
    let (Some(email), Some(code)) = (body.get("email"), body.get("otp")) else {
        return refuse(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    };

    match code.as_str() {
        RIGHT_CODE => use_right_code(&history, email),
        EXPIRED_CODE => refuse(StatusCode::BAD_REQUEST, "OTP_EXPIRED"),
        CODE_WITH_TOO_MANY_TRIES => refuse(StatusCode::FORBIDDEN, "TOO_MANY_ATTEMPTS"),
        _ => refuse(StatusCode::BAD_REQUEST, "INVALID_OTP"),
    }
}

fn use_right_code(history: &History, email: &str) -> Response {
    let mut signed_in = history.signed_in.lock().unwrap();
    if signed_in.iter().any(|earlier| earlier == email) {
        return refuse(StatusCode::BAD_REQUEST, "INVALID_OTP");
    }
    signed_in.push(email.to_string());

    let (name, _domain) = email.split_once('@').unwrap();
    format!(r#"{{"token":"neon-token","user":{{"id":"{name}-id","email":"{email}"}}}}"#)
        .into_response()
}

fn refuse(status: StatusCode, code: &str) -> Response {
    (status, format!(r#"{{"code":"{code}"}}"#)).into_response()
}
