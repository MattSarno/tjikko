use std::time::Duration;

use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use sha2::{Digest, Sha256};

pub const LONGEST_TIME_AWAY_DAYS: i32 = 30;
pub const LONGEST_SESSION_DAYS: i32 = 365;

const SESSION_COOKIE: &str = "__Host-session";
const COOKIE_LIFETIME: Duration = Duration::from_secs(LONGEST_SESSION_DAYS as u64 * 24 * 60 * 60);

pub struct SessionId(String);

impl SessionId {
    pub fn generate() -> std::io::Result<Self> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes)?;

        let mut hex = String::new();
        for byte in bytes {
            hex.push_str(&format!("{byte:02x}"));
        }

        Ok(Self(hex))
    }

    pub fn from_cookies(cookies: &CookieJar) -> Option<Self> {
        let cookie = cookies.get(SESSION_COOKIE)?;
        Some(Self(cookie.value().to_string()))
    }

    pub fn to_cookie(&self) -> Cookie<'static> {
        Cookie::build((SESSION_COOKIE, self.0.clone()))
            .path("/")
            .http_only(true)
            .secure(true)
            .same_site(SameSite::Lax)
            .max_age(COOKIE_LIFETIME.try_into().expect("a year fits in a cookie"))
            .build()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn hash(&self) -> Vec<u8> {
        Sha256::digest(&self.0).to_vec()
    }
}
