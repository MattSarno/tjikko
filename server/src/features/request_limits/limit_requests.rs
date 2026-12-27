use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header::RETRY_AFTER},
    middleware::{Next, from_fn_with_state},
    response::{IntoResponse, Response},
};
use sqlx::PgPool;
use tokio::time::Instant;

use super::visitor::Visitor;

const REQUESTS_A_MINUTE: u32 = 60;
const MINUTE: Duration = Duration::from_secs(60);

#[derive(Clone)]
struct RequestLimits {
    current_minute: Arc<Mutex<CurrentMinute>>,
    visitor_address_header: Option<String>,
}

impl RequestLimits {
    fn new(visitor_address_header: Option<String>) -> Self {
        Self {
            current_minute: Arc::new(Mutex::new(CurrentMinute::start())),
            visitor_address_header,
        }
    }

    fn count(&self, headers: &HeaderMap) -> Result<(), TooManyRequests> {
        let visitor = Visitor::identify(headers, self.visitor_address_header.as_deref());

        self.current_minute.lock().unwrap().count(visitor)
    }
}

struct CurrentMinute {
    started: Instant,
    requests_by_home: HashMap<String, u32>,
}

impl CurrentMinute {
    fn start() -> Self {
        Self {
            started: Instant::now(),
            requests_by_home: HashMap::new(),
        }
    }

    fn count(&mut self, visitor: Visitor) -> Result<(), TooManyRequests> {
        if self.started.elapsed() >= MINUTE {
            *self = Self::start();
        }

        let requests = self.requests_by_home.entry(visitor.home).or_default();
        if *requests == REQUESTS_A_MINUTE {
            return Err(TooManyRequests {
                wait: MINUTE.saturating_sub(self.started.elapsed()),
            });
        }

        *requests += 1;
        Ok(())
    }
}

struct TooManyRequests {
    wait: Duration,
}

impl IntoResponse for TooManyRequests {
    fn into_response(self) -> Response {
        let wait_seconds = self.wait.as_secs_f64().ceil() as u64;

        (
            StatusCode::TOO_MANY_REQUESTS,
            [(RETRY_AFTER, wait_seconds.to_string())],
        )
            .into_response()
    }
}

pub fn limit_requests(
    router: Router<PgPool>,
    visitor_address_header: Option<String>,
) -> Router<PgPool> {
    let limits = RequestLimits::new(visitor_address_header);

    router.layer(from_fn_with_state(limits, refuse_too_many))
}

async fn refuse_too_many(
    State(limits): State<RequestLimits>,
    request: Request,
    next: Next,
) -> Response {
    match limits.count(request.headers()) {
        Ok(()) => next.run(request).await,
        Err(too_many) => too_many.into_response(),
    }
}
