use reqwest::Client;
use serde::Serialize;

const SIGN_IN_CODE_TYPE: &str = "sign-in";

#[derive(Serialize)]
struct SendCode<'a> {
    email: &'a str,
    r#type: &'a str,
}

#[derive(Clone)]
pub struct SignInCodes {
    neon_url: String,
    client: Client,
}

impl SignInCodes {
    pub fn new(neon_url: String) -> Self {
        Self {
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
            .json(&body)
            .send()
            .await
            .map_err(|error| format!("Could not reach Neon to send a sign-in code.\n{error:?}"))?;

        Ok(())
    }
}
