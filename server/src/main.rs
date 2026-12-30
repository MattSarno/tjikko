use std::{env, process::exit};

use server::{LISTENING_ON, features::time::Clock};
use sqlx::{Connection, PgConnection, PgPool};

#[tokio::main]
async fn main() {
    if let Err(message) = start_server().await {
        eprintln!("{message}");
        exit(1);
    }
}

async fn start_server() -> Result<(), String> {
    let database_url = read_setting(
        "DATABASE_URL",
        "For a local database, set it to postgres:///tjikko",
    )?;
    let application_url = read_setting(
        "APPLICATION_URL",
        "For local development, set it to http://localhost:5173",
    )?;
    let auth_provider_url = read_setting(
        "AUTH_PROVIDER_URL",
        "Copy the Auth URL from the Neon console, under Settings > Better Auth > Project Info",
    )?;

    let visitor_address_header = env::var("VISITOR_ADDRESS_HEADER").ok();

    let pool = connect_to_database(&database_url).await?;

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    println!("{LISTENING_ON}http://{}", listener.local_addr().unwrap());

    axum::serve(
        listener,
        server::app(
            pool,
            application_url,
            auth_provider_url,
            visitor_address_header,
            Clock::Real,
        ),
    )
    .await
    .unwrap();

    Ok(())
}

fn read_setting(name: &str, how_to_set: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} is not set. {how_to_set}"))
}

async fn connect_to_database(url: &str) -> Result<PgPool, String> {
    prepare_database_tables(url).await?;

    PgPool::connect(url)
        .await
        .map_err(|error| format!("Could not connect to the database.\n{error}"))
}

async fn prepare_database_tables(url: &str) -> Result<(), String> {
    let mut connection = PgConnection::connect(url).await.map_err(|error| {
        format!("Could not connect to the database. Is Postgres running, and is DATABASE_URL right?\n{error}")
    })?;

    sqlx::migrate!()
        .run(&mut connection)
        .await
        .map_err(|error| format!("Could not prepare the database tables.\n{error}"))?;

    Ok(())
}
