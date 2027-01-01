use std::ops::RangeInclusive;

use axum::{
    Extension,
    extract::{FromRequestParts, rejection::ExtensionRejection},
    http::{HeaderMap, request::Parts},
};

use super::{calendar::Date, clock::Clock};

const MINUTES_FROM_UTC_HEADER: &str = "Minutes-From-UTC";
const TIME_ZONES: RangeInclusive<i64> = -12 * 60..=14 * 60;
const UTC: i64 = 0;

pub struct Today(pub Date);

impl<S: Send + Sync> FromRequestParts<S> for Today {
    type Rejection = ExtensionRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ExtensionRejection> {
        let Extension(clock) = Extension::<Clock>::from_request_parts(parts, state).await?;
        let minutes_from_utc = read_time_zone(&parts.headers).unwrap_or(UTC);

        Ok(Self(clock.today(minutes_from_utc)))
    }
}

fn read_time_zone(headers: &HeaderMap) -> Option<i64> {
    let minutes = headers.get(MINUTES_FROM_UTC_HEADER)?.to_str().ok()?;

    minutes
        .parse()
        .ok()
        .filter(|minutes| TIME_ZONES.contains(minutes))
}
