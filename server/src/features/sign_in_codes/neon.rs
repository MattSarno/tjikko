use std::time::Duration;

use reqwest::{Client, RequestBuilder, header::ORIGIN};
use serde::{Deserialize, Serialize};

const SEND_CODE_PATH: &str = "/email-otp/send-verification-otp";
const VERIFY_CODE_PATH: &str = "/sign-in/email-otp";
const SIGN_IN_CODE_TYPE: &str = "sign-in";
const TIMEOUT_WAIT: Duration = Duration::from_secs(10);

#[derive(Serialize)]
struct SendCode<'a> {
    email: &'a str,
    r#type: &'a str,
}

#[derive(Serialize)]
struct VerifyCode<'a> {
    email: &'a str,
    otp: &'a str,
}

#[derive(Deserialize)]
struct VerifiedCode {
    user: VerifiedUser,
}

#[derive(Deserialize)]
pub struct VerifiedUser {
    #[serde(rename = "id")]
    pub auth_provider_id: String,
    pub email: String,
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

        self.post(SEND_CODE_PATH, &body)
            .send()
            .await
            .map_err(|error| format!("Could not reach Neon to send a sign-in code.\n{error:?}"))?
            .error_for_status()
            .map_err(|error| format!("Neon did not send the sign-in code.\n{error:?}"))?;

        Ok(())
    }

    pub async fn verify(&self, email: &str, code: &str) -> Result<VerifiedUser, String> {
        let body = VerifyCode { email, otp: code };

        let response = self
            .post(VERIFY_CODE_PATH, &body)
            .send()
            .await
            .map_err(|error| format!("Could not reach Neon to check a sign-in code.\n{error:?}"))?
            .error_for_status()
            .map_err(|error| format!("Neon did not accept the sign-in code.\n{error:?}"))?;

        let verified: VerifiedCode = response.json().await.map_err(|error| {
            format!("Neon's response to a sign-in code made no sense.\n{error:?}")
        })?;

        Ok(verified.user)
    }

    fn post(&self, path: &str, body: &impl Serialize) -> RequestBuilder {
        self.client
            .post(format!("{}{path}", self.neon_url))
            .header(ORIGIN, &self.application_url)
            .json(body)
            .timeout(TIMEOUT_WAIT)
    }
}
