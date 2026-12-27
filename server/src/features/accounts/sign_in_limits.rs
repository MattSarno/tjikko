use axum::{
    http::{HeaderMap, StatusCode, header::RETRY_AFTER},
    response::{IntoResponse, Response},
};
use sqlx::PgPool;

use super::{sign_in_attempts::save_unless_limited, visitor::identify_visitor};

pub const LONGEST_LIMIT: f64 = DAY;

const ASK_FOR_CODE: Action = Action {
    name: "ask for code",
    limits: &[
        Limit::new(CountedBy::Email, 1, MINUTE),
        Limit::new(CountedBy::Email, 10, DAY),
        Limit::new(CountedBy::Visitor, 10, HOUR),
        Limit::new(CountedBy::Everyone, 100, HOUR),
    ],
};

const TRY_CODE: Action = Action {
    name: "try code",
    limits: &[
        Limit::new(CountedBy::Email, 20, DAY),
        Limit::new(CountedBy::Visitor, 30, HOUR),
    ],
};

const DAY: f64 = 24.0 * HOUR;
const HOUR: f64 = 60.0 * MINUTE;
const MINUTE: f64 = 60.0;

pub enum CountedBy {
    Email,
    Visitor,
    Everyone,
}

pub enum Refusal {
    TooMany { wait_seconds: f64 },
    CouldNotCount,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        match self {
            Self::TooMany { wait_seconds } => {
                let wait = (wait_seconds.ceil() as u64).to_string();
                (StatusCode::TOO_MANY_REQUESTS, [(RETRY_AFTER, wait)]).into_response()
            }
            Self::CouldNotCount => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
}

#[derive(Clone)]
pub struct SignInLimits {
    pool: PgPool,
    visitor_address_header: Option<String>,
}

impl SignInLimits {
    pub fn new(pool: PgPool, visitor_address_header: Option<String>) -> Self {
        Self {
            pool,
            visitor_address_header,
        }
    }

    pub async fn count_code_request(
        &self,
        email: &str,
        headers: &HeaderMap,
    ) -> Result<(), Refusal> {
        self.count(&ASK_FOR_CODE, email, headers).await
    }

    pub async fn count_code_try(&self, email: &str, headers: &HeaderMap) -> Result<(), Refusal> {
        self.count(&TRY_CODE, email, headers).await
    }

    async fn count(
        &self,
        action: &Action,
        email: &str,
        headers: &HeaderMap,
    ) -> Result<(), Refusal> {
        let email = email.to_lowercase();
        let visitor = identify_visitor(headers, self.visitor_address_header.as_deref());

        let wait = save_unless_limited(&self.pool, action, &email, &visitor)
            .await
            .map_err(|error| {
                eprintln!("Could not count a sign-in attempt.\n{error}");
                Refusal::CouldNotCount
            })?;

        match wait {
            Some(wait_seconds) => Err(Refusal::TooMany { wait_seconds }),
            None => Ok(()),
        }
    }
}

pub struct Action {
    pub name: &'static str,
    pub limits: &'static [Limit],
}

pub struct Limit {
    pub counted_by: CountedBy,
    pub attempts: i64,
    pub seconds: f64,
}

impl Limit {
    const fn new(counted_by: CountedBy, attempts: i64, seconds: f64) -> Self {
        Self {
            counted_by,
            attempts,
            seconds,
        }
    }
}
