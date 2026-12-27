use sqlx::PgPool;

use super::browser_id::BrowserId;

const LONGEST_CODE_MINUTES: i32 = 15;

pub async fn remember_browser(pool: &PgPool, email: &str) -> Result<BrowserId, sqlx::Error> {
    delete_old_requests(pool).await?;
    let browser_id = BrowserId::generate()?;

    sqlx::query(
        "INSERT INTO code_requests (email, browser_id_hash) VALUES ($1, $2)
         ON CONFLICT (email) DO UPDATE
         SET browser_id_hash = EXCLUDED.browser_id_hash, asked_at = now()",
    )
    .bind(email.to_lowercase())
    .bind(browser_id.hash())
    .execute(pool)
    .await?;

    Ok(browser_id)
}

pub async fn is_latest_browser_to_ask(
    pool: &PgPool,
    email: &str,
    browser_id: &BrowserId,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT FROM code_requests
             WHERE email = $1
               AND browser_id_hash = $2
               AND asked_at > now() - make_interval(mins => $3)
         )",
    )
    .bind(email.to_lowercase())
    .bind(browser_id.hash())
    .bind(LONGEST_CODE_MINUTES)
    .fetch_one(pool)
    .await
}

async fn delete_old_requests(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM code_requests WHERE asked_at <= now() - make_interval(mins => $1)")
        .bind(LONGEST_CODE_MINUTES)
        .execute(pool)
        .await?;

    Ok(())
}
