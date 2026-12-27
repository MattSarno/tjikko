use axum_extra::extract::{
    CookieJar,
    cookie::{Cookie, SameSite},
};

use super::secret::{generate_secret, hash_secret};

const BROWSER_COOKIE: &str = "__Host-asked-for-code";

pub struct BrowserId(String);

impl BrowserId {
    pub fn generate() -> std::io::Result<Self> {
        Ok(Self(generate_secret()?))
    }

    pub fn from_cookies(cookies: &CookieJar) -> Option<Self> {
        let cookie = cookies.get(BROWSER_COOKIE)?;
        Some(Self(cookie.value().to_string()))
    }

    pub fn to_cookie(&self) -> Cookie<'static> {
        Cookie::build((BROWSER_COOKIE, self.0.clone()))
            .path("/")
            .http_only(true)
            .secure(true)
            .same_site(SameSite::Lax)
            .build()
    }

    pub fn hash(&self) -> Vec<u8> {
        hash_secret(&self.0)
    }
}
