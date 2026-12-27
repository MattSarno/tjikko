use std::{
    env,
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

use reqwest::{
    Client, Url,
    header::{CONTENT_TYPE, COOKIE},
};
use server::LISTENING_ON;
use sqlx::PgPool;

use crate::{
    browser::ask_for_code,
    pretend_neon::{PretendNeon, RIGHT_CODE, TRUSTED_WEBSITE},
};

pub async fn log_after_asking_for_code(pool: &PgPool, neon: &PretendNeon) -> String {
    let body = r#"{"email":"fern@example.com"}"#.to_string();
    log_after_posting(pool, neon, "/api/sign-in-codes", body, "").await
}

pub async fn log_after_signing_in(pool: &PgPool, neon: &PretendNeon) -> String {
    let body = format!(r#"{{"email":"fern@example.com","code":"{RIGHT_CODE}"}}"#);
    let asked = ask_for_code(pool, "fern@example.com").await;
    log_after_posting(pool, neon, "/api/session", body, &asked).await
}

async fn log_after_posting(
    pool: &PgPool,
    neon: &PretendNeon,
    path: &str,
    body: String,
    cookie: &str,
) -> String {
    let database_url = database_url(pool);

    let mut server = Command::new(env!("CARGO_BIN_EXE_server"))
        .env("DATABASE_URL", database_url.as_str())
        .env("APPLICATION_URL", TRUSTED_WEBSITE)
        .env("AUTH_PROVIDER_URL", &neon.url)
        .env("PORT", "0")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let server_url = wait_for_url(&mut server);
    post(format!("{server_url}{path}"), body, cookie).await;

    server.kill().unwrap();
    let output = server.wait_with_output().unwrap();
    String::from_utf8(output.stderr).unwrap()
}

fn database_url(pool: &PgPool) -> Url {
    let mut url = Url::parse(&env::var("DATABASE_URL").unwrap()).unwrap();
    url.set_path(pool.connect_options().get_database().unwrap());
    url
}

fn wait_for_url(server: &mut Child) -> String {
    let mut line = String::new();
    BufReader::new(server.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();

    line.trim()
        .strip_prefix(LISTENING_ON)
        .expect("the server did not start")
        .to_string()
}

async fn post(url: String, body: String, cookie: &str) {
    Client::new()
        .post(url)
        .header("Sec-Fetch-Site", "same-origin")
        .header(CONTENT_TYPE, "application/json")
        .header(COOKIE, cookie)
        .body(body)
        .send()
        .await
        .unwrap();
}
