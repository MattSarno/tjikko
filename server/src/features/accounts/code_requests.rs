use sqlx::PgPool;

use super::browser_id::BrowserId;

pub const TRIES_PER_CODE: i32 = 5;

const LONGEST_CODE_MINUTES: i32 = 15;

pub async fn remember_browser(pool: &PgPool, email: &str) -> Result<BrowserId, sqlx::Error> {
    delete_old_requests(pool).await?;
    let browser_id = BrowserId::generate()?;

    sqlx::query(
        "INSERT INTO code_requests (email, browser_id_hash) VALUES ($1, $2)
         ON CONFLICT (email) DO UPDATE
         SET browser_id_hash = EXCLUDED.browser_id_hash, asked_at = now(), tries = 0",
    )
    .bind(email.to_lowercase())
    .bind(browser_id.hash())
    .execute(pool)
    .await?;

    Ok(browser_id)
}

pub async fn count_try(
    pool: &PgPool,
    email: &str,
    browser_id: &BrowserId,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE code_requests SET tries = tries + 1
         WHERE email = $1
           AND browser_id_hash = $2
           AND asked_at > now() - make_interval(mins => $3)
         RETURNING tries",
    )
    .bind(email.to_lowercase())
    .bind(browser_id.hash())
    .bind(LONGEST_CODE_MINUTES)
    .fetch_optional(pool)
    .await
}

async fn delete_old_requests(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM code_requests WHERE asked_at <= now() - make_interval(mins => $1)")
        .bind(LONGEST_CODE_MINUTES)
        .execute(pool)
        .await?;

    Ok(())
}
