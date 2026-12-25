use sqlx::PgPool;

use super::session_id::SessionId;

pub async fn start_session(
    pool: &PgPool,
    auth_provider_id: &str,
    email: &str,
) -> Result<SessionId, sqlx::Error> {
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (auth_provider_id, email) VALUES ($1, $2)
         ON CONFLICT (auth_provider_id) DO UPDATE SET email = EXCLUDED.email
         RETURNING id",
    )
    .bind(auth_provider_id)
    .bind(email)
    .fetch_one(pool)
    .await?;

    let session_id = SessionId::generate()?;

    sqlx::query("INSERT INTO sessions (id_hash, user_id) VALUES ($1, $2)")
        .bind(session_id.hash())
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(session_id)
}
