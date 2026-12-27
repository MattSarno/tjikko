use std::time::Duration;

use reqwest::{Client, RequestBuilder, StatusCode, header::ORIGIN, redirect::Policy};
use serde::{Deserialize, Serialize};

use super::outcomes::{CodeCheck, CodeDelivery, VerifiedUser};

const CODE_LENGTH: usize = 6;
const SEND_CODE_PATH: &str = "/email-otp/send-verification-otp";
const VERIFY_CODE_PATH: &str = "/sign-in/email-otp";
const SIGN_IN_CODE_TYPE: &str = "sign-in";
const WRONG_CODE_REASON: &str = "INVALID_OTP";
const EXPIRED_CODE_REASON: &str = "OTP_EXPIRED";
const TOO_MANY_TRIES_REASON: &str = "TOO_MANY_ATTEMPTS";
const TIMEOUT_WAIT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub struct SignInCodes {
    application_url: String,
    neon_url: String,
    client: Client,
}

impl SignInCodes {
    pub fn new(application_url: String, neon_url: String) -> Self {
        let client = Client::builder()
            .redirect(Policy::none())
            .build()
            .expect("could not set up the client that talks to Neon");

        Self {
            application_url,
            neon_url,
            client,
        }
    }

    pub async fn send(&self, email: &str) -> CodeDelivery {
        self.try_to_send(email).await.unwrap_or_else(|problem| {
            eprintln!("{problem}");
            CodeDelivery::Unavailable
        })
    }

    pub async fn verify(&self, email: &str, code: &str) -> CodeCheck {
        self.try_to_verify(email, code)
            .await
            .unwrap_or_else(|problem| {
                eprintln!("{problem}");
                CodeCheck::Unavailable
            })
    }

    async fn try_to_send(&self, email: &str) -> Result<CodeDelivery, String> {
        let body = SendCode {
            email,
            r#type: SIGN_IN_CODE_TYPE,
        };

        let response = self
            .post(SEND_CODE_PATH, &body)
            .send()
            .await
            .map_err(|error| {
                let error = error.without_url();
                format!("Could not reach Neon to send a sign-in code.\n{error:?}")
            })?;

        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            return Ok(CodeDelivery::LimitReached);
        }

        if !status.is_success() {
            return Err(format!("Neon did not send the sign-in code: {status}."));
        }

        Ok(CodeDelivery::Sent {
            code_length: CODE_LENGTH,
        })
    }

    async fn try_to_verify(&self, email: &str, code: &str) -> Result<CodeCheck, String> {
        if !is_possible_code(code) {
            return Ok(CodeCheck::Malformed);
        }

        let body = VerifyCode { email, otp: code };

        let response = self
            .post(VERIFY_CODE_PATH, &body)
            .send()
            .await
            .map_err(|error| {
                let error = error.without_url();
                format!("Could not reach Neon to check a sign-in code.\n{error:?}")
            })?;

        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            return Ok(CodeCheck::LimitReached);
        }

        if !status.is_success() {
            let refusal: Refusal = response.json().await.map_err(|_| {
                format!("Neon could not check a sign-in code: {status}, with no readable reason.")
            })?;

            return match refusal.reason.as_str() {
                WRONG_CODE_REASON => Ok(CodeCheck::Wrong),
                EXPIRED_CODE_REASON => Ok(CodeCheck::Expired),
                TOO_MANY_TRIES_REASON => Ok(CodeCheck::TooManyTries),
                other => {
                    let reason = reason_safe_to_log(other);
                    Err(format!(
                        "Neon refused to check a sign-in code: {status}, {reason}."
                    ))
                }
            };
        }

        let verified: VerifiedCode = response.json().await.map_err(|_| {
            format!("Neon accepted a sign-in code: {status}, but did not say whose it was.")
        })?;

        Ok(CodeCheck::Right(VerifiedUser {
            auth_provider_id: verified.user.id,
            email: verified.user.email,
        }))
    }

    fn post(&self, path: &str, body: &impl Serialize) -> RequestBuilder {
        self.client
            .post(format!("{}{path}", self.neon_url))
            .header(ORIGIN, &self.application_url)
            .json(body)
            .timeout(TIMEOUT_WAIT)
    }
}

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
    user: NeonUser,
}

#[derive(Deserialize)]
struct NeonUser {
    id: String,
    email: String,
}

#[derive(Deserialize)]
struct Refusal {
    #[serde(rename = "code")]
    reason: String,
}

fn is_possible_code(code: &str) -> bool {
    code.len() == CODE_LENGTH && code.chars().all(|digit| digit.is_ascii_digit())
}

fn reason_safe_to_log(reason: &str) -> &str {
    let looks_like_error_name = reason
        .chars()
        .all(|letter| letter.is_ascii_uppercase() || letter == '_');

    if looks_like_error_name {
        reason
    } else {
        "with a reason that is not safe to log"
    }
}
