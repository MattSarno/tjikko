use std::process::exit;

use sqlx::{Connection, PgConnection};

#[tokio::main]
async fn main() {
    if let Err(message) = prepare_database_tables().await {
        eprintln!("{message}");
        exit(1);
    }

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap();
    axum::serve(listener, server::app()).await.unwrap();
}

async fn prepare_database_tables() -> Result<(), String> {
    let url = std::env::var("DATABASE_URL").map_err(|_| {
        "DATABASE_URL is not set. For a local database, set it to postgres:///tjikko".to_string()
    })?;

    let mut connection = PgConnection::connect(&url).await.map_err(|error| {
        format!("Could not connect to the database. Is Postgres running, and is DATABASE_URL right?\n{error}")
    })?;

    sqlx::migrate!()
        .run(&mut connection)
        .await
        .map_err(|error| format!("Could not prepare the database tables.\n{error}"))?;

    Ok(())
}
