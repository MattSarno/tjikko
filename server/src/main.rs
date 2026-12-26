use std::{env, process::exit};

use sqlx::{Connection, PgConnection, PgPool};

#[tokio::main]
async fn main() {
    if let Err(message) = start_server().await {
        eprintln!("{message}");
        exit(1);
    }
}

async fn start_server() -> Result<(), String> {
    let application_url = read_application_url()?;
    let pool = connect_to_database().await?;

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    axum::serve(listener, server::app(pool, application_url, String::new()))
        .await
        .unwrap();

    Ok(())
}

fn read_application_url() -> Result<String, String> {
    env::var("APPLICATION_URL").map_err(|_| {
        "APPLICATION_URL is not set. For local development, set it to http://localhost:5173"
            .to_string()
    })
}

async fn connect_to_database() -> Result<PgPool, String> {
    let url = env::var("DATABASE_URL").map_err(|_| {
        "DATABASE_URL is not set. For a local database, set it to postgres:///tjikko".to_string()
    })?;

    prepare_database_tables(&url).await?;

    PgPool::connect(&url)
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
