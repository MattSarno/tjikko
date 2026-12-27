use axum::{
    http::{HeaderMap, HeaderName, StatusCode, header::RETRY_AFTER},
    response::{IntoResponse, Response},
};
use sqlx::PgPool;

use super::{
    sign_in_attempts::{Attempt, save_unless_limited},
    visitor::Visitor,
};

pub const LONGEST_LIMIT: f64 = DAY;

pub const ASK_FOR_CODE: Action = Action {
    name: "ask for code",
    limits: &[
        Limit::new(CountedBy::Email, 1, MINUTE),
        Limit::new(CountedBy::Email, 10, DAY),
        Limit::new(CountedBy::Visitor, 10, HOUR),
        Limit::new(CountedBy::Neighborhood, 30, HOUR),
        Limit::new(CountedBy::Everyone, 100, HOUR),
    ],
};

const TRY_CODE: Action = Action {
    name: "try code",
    limits: &[
        Limit::new(CountedBy::Code, 20, DAY),
        Limit::new(CountedBy::Visitor, 30, HOUR),
    ],
};

const DAY: f64 = 24.0 * HOUR;
const HOUR: f64 = 60.0 * MINUTE;
const MINUTE: f64 = 60.0;

pub type RetryAfter = [(HeaderName, String); 1];

pub enum CountedBy {
    Email,
    Code,
    Visitor,
    Neighborhood,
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
                (StatusCode::TOO_MANY_REQUESTS, retry_after(wait_seconds)).into_response()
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
    ) -> Result<Option<RetryAfter>, Refusal> {
        let next_wait_seconds = self.count(&ASK_FOR_CODE, email, headers).await?;
        Ok(next_wait_seconds.map(retry_after))
    }

    pub async fn count_code_try(&self, email: &str, headers: &HeaderMap) -> Result<(), Refusal> {
        self.count(&TRY_CODE, email, headers).await?;
        Ok(())
    }

    async fn count(
        &self,
        action: &Action,
        email: &str,
        headers: &HeaderMap,
    ) -> Result<Option<f64>, Refusal> {
        let email = email.to_lowercase();
        let visitor = Visitor::identify(headers, self.visitor_address_header.as_deref());

        let attempt = save_unless_limited(&self.pool, action, &email, &visitor)
            .await
            .map_err(|error| {
                eprintln!("Could not count a sign-in attempt.\n{error}");
                Refusal::CouldNotCount
            })?;

        match attempt {
            Attempt::Saved {
                next_wait_seconds,
                used_up_everyones_limit,
            } => {
                if used_up_everyones_limit {
                    eprintln!(
                        "Nobody new can sign in for now. The limit everyone shares is used up."
                    );
                }
                Ok(next_wait_seconds)
            }
            Attempt::Limited { wait_seconds } => Err(Refusal::TooMany { wait_seconds }),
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

fn retry_after(wait_seconds: f64) -> RetryAfter {
    [(RETRY_AFTER, (wait_seconds.ceil() as u64).to_string())]
}
