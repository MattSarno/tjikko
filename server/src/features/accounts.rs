use sha2::{Digest, Sha256};
use sqlx::PgPool;

#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
}

pub async fn start_session(
    pool: &PgPool,
    neon_id: &str,
    email: &str,
) -> Result<String, sqlx::Error> {
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (neon_id, email) VALUES ($1, $2)
         ON CONFLICT (neon_id) DO UPDATE SET email = EXCLUDED.email
         RETURNING id",
    )
    .bind(neon_id)
    .bind(email)
    .fetch_one(pool)
    .await?;

    let session_id = new_session_id()?;

    sqlx::query("INSERT INTO sessions (id_hash, user_id) VALUES ($1, $2)")
        .bind(hash(&session_id))
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(session_id)
}

pub async fn find_user(pool: &PgPool, session_id: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as(
        "SELECT users.id, users.email
         FROM sessions
         JOIN users ON users.id = sessions.user_id
         WHERE sessions.id_hash = $1",
    )
    .bind(hash(session_id))
    .fetch_optional(pool)
    .await
}

fn new_session_id() -> std::io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;

    let mut hex = String::new();
    for byte in bytes {
        hex.push_str(&format!("{byte:02x}"));
    }

    Ok(hex)
}

fn hash(session_id: &str) -> Vec<u8> {
    Sha256::digest(session_id).to_vec()
}
