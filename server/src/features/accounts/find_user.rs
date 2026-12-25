use sqlx::PgPool;

use super::session_id::SessionId;

#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
}

pub async fn find_user(pool: &PgPool, session_id: &SessionId) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as(
        "SELECT users.id, users.email
         FROM sessions
         JOIN users ON users.id = sessions.user_id
         WHERE sessions.id_hash = $1",
    )
    .bind(session_id.hash())
    .fetch_optional(pool)
    .await
}
