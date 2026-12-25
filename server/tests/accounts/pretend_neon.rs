use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use tokio::net::TcpListener;

pub struct PretendNeon {
    pub url: String,
    emailed: Arc<Mutex<Vec<String>>>,
}

impl PretendNeon {
    pub async fn start() -> Self {
        let emailed = Arc::new(Mutex::new(Vec::new()));
        let router = Router::new()
            .route(
                "/neondb/auth/email-otp/send-verification-otp",
                post(send_code),
            )
            .with_state(emailed.clone());

        Self {
            url: serve(router).await,
            emailed,
        }
    }

    pub async fn start_broken() -> Self {
        let router = Router::new().fallback(|| async { StatusCode::INTERNAL_SERVER_ERROR });

        Self {
            url: serve(router).await,
            emailed: Arc::default(),
        }
    }

    pub fn emailed(&self) -> Vec<String> {
        self.emailed.lock().unwrap().clone()
    }
}

async fn serve(router: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await });

    format!("http://{address}/neondb/auth")
}

async fn send_code(
    State(emailed): State<Arc<Mutex<Vec<String>>>>,
    Json(body): Json<HashMap<String, String>>,
) -> Result<&'static str, StatusCode> {
    if body.get("type").map(String::as_str) != Some("sign-in") {
        return Err(StatusCode::BAD_REQUEST);
    }

    let email = body.get("email").ok_or(StatusCode::BAD_REQUEST)?;
    emailed.lock().unwrap().push(email.clone());

    Ok(r#"{"success":true}"#)
}
