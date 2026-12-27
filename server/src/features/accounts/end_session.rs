use sqlx::PgPool;

use super::session_id::SessionId;

pub async fn end_session(pool: &PgPool, session_id: &SessionId) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE id_hash = $1")
        .bind(session_id.hash())
        .execute(pool)
        .await?;

    Ok(())
}
