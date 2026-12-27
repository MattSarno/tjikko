use sqlx::PgPool;

use super::session_id::{LONGEST_SESSION_DAYS, LONGEST_TIME_AWAY_DAYS, SessionId};

#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
}

#[derive(sqlx::FromRow)]
struct ActiveSession {
    #[sqlx(flatten)]
    user: User,
    unused_for_a_day: bool,
}

pub async fn resume_session(
    pool: &PgPool,
    session_id: &SessionId,
) -> Result<Option<User>, sqlx::Error> {
    let Some(session) = find_active_session(pool, session_id).await? else {
        return Ok(None);
    };

    if session.unused_for_a_day {
        record_visit(pool, session_id).await?;
    }

    Ok(Some(session.user))
}

async fn find_active_session(
    pool: &PgPool,
    session_id: &SessionId,
) -> Result<Option<ActiveSession>, sqlx::Error> {
    sqlx::query_as(
        "SELECT users.id, users.email,
                sessions.last_used_at <= now() - interval '1 day' AS unused_for_a_day
         FROM sessions
         JOIN users ON users.id = sessions.user_id
         WHERE sessions.id_hash = $1
           AND sessions.last_used_at > now() - make_interval(days => $2)
           AND sessions.started_at > now() - make_interval(days => $3)",
    )
    .bind(session_id.hash())
    .bind(LONGEST_TIME_AWAY_DAYS)
    .bind(LONGEST_SESSION_DAYS)
    .fetch_optional(pool)
    .await
}

async fn record_visit(pool: &PgPool, session_id: &SessionId) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sessions SET last_used_at = now() WHERE id_hash = $1")
        .bind(session_id.hash())
        .execute(pool)
        .await?;

    Ok(())
}
