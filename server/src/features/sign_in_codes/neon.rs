use std::time::Duration;

use reqwest::{Client, header::ORIGIN};
use serde::Serialize;

const SIGN_IN_CODE_TYPE: &str = "sign-in";
const TIMEOUT_WAIT: Duration = Duration::from_secs(10);

#[derive(Serialize)]
struct SendCode<'a> {
    email: &'a str,
    r#type: &'a str,
}

#[derive(Clone)]
pub struct SignInCodes {
    application_url: String,
    neon_url: String,
    client: Client,
}

impl SignInCodes {
    pub fn new(application_url: String, neon_url: String) -> Self {
        Self {
            application_url,
            neon_url,
            client: Client::new(),
        }
    }

    pub async fn send(&self, email: &str) -> Result<(), String> {
        let body = SendCode {
            email,
            r#type: SIGN_IN_CODE_TYPE,
        };

        self.client
            .post(format!("{}/email-otp/send-verification-otp", self.neon_url))
            .header(ORIGIN, &self.application_url)
            .json(&body)
            .timeout(TIMEOUT_WAIT)
            .send()
            .await
            .map_err(|error| format!("Could not reach Neon to send a sign-in code.\n{error:?}"))?
            .error_for_status()
            .map_err(|error| format!("Neon did not send the sign-in code.\n{error:?}"))?;

        Ok(())
    }
}
