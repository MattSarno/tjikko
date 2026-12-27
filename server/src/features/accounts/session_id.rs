use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};
use sha2::{Digest, Sha256};

const SESSION_COOKIE: &str = "__Host-session";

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
            .build()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn hash(&self) -> Vec<u8> {
        Sha256::digest(&self.0).to_vec()
    }
}
