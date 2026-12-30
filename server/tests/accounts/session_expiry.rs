use sqlx::PgPool;

use crate::browser::{email_shown, sign_in};

#[sqlx::test]
async fn visiting_keeps_you_signed_in(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    for _ in 1..=3 {
        let_days_pass(&pool, 29).await;
        assert_signed_in(&pool, &session).await;
    }
}

#[sqlx::test]
async fn thirty_days_away_signs_you_out(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let_days_pass(&pool, 30).await;

    assert_eq!(email_shown(&pool, &session).await, None);
}

#[sqlx::test]
async fn visiting_does_not_revive_an_expired_session(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;
    let_days_pass(&pool, 30).await;

    let first_visit = email_shown(&pool, &session).await;
    let second_visit = email_shown(&pool, &session).await;

    assert_eq!(first_visit, None);
    assert_eq!(second_visit, None);
}

#[sqlx::test]
async fn a_year_signs_you_out_even_if_you_keep_visiting(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    for _ in 1..=13 {
        let_days_pass(&pool, 28).await;
        assert_signed_in(&pool, &session).await;
    }

    let_days_pass(&pool, 1).await;
    assert_eq!(email_shown(&pool, &session).await, None);
}

async fn assert_signed_in(pool: &PgPool, session_id: &str) {
    let email = email_shown(pool, session_id).await;
    assert_eq!(email.as_deref(), Some("fern@example.com"));
}

async fn let_days_pass(pool: &PgPool, days: i32) {
    sqlx::query(
        "UPDATE sessions
         SET started_at = started_at - make_interval(days => $1),
             last_used_at = last_used_at - make_interval(days => $1)",
    )
    .bind(days)
    .execute(pool)
    .await
    .unwrap();
}
