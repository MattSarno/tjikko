use sqlx::PgPool;

use crate::browser::{email_shown, sign_in};

#[sqlx::test]
async fn first_sign_in_creates_user(pool: PgPool) {
    let session = sign_in(&pool, "neon-fern", "fern@example.com").await;

    let email = email_shown(&pool, &session).await;
    assert_eq!(email.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn second_sign_in_keeps_both_sessions(pool: PgPool) {
    let laptop = sign_in(&pool, "neon-fern", "fern@example.com").await;
    let phone = sign_in(&pool, "neon-fern", "fern@example.com").await;
    assert_ne!(laptop, phone);

    let on_laptop = email_shown(&pool, &laptop).await;
    let on_phone = email_shown(&pool, &phone).await;
    assert_eq!(on_laptop.as_deref(), Some("fern@example.com"));
    assert_eq!(on_phone.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn changed_email_keeps_same_user(pool: PgPool) {
    let laptop = sign_in(&pool, "neon-fern", "fern@example.com").await;
    sign_in(&pool, "neon-fern", "fern@new.example.com").await;

    let on_laptop = email_shown(&pool, &laptop).await;
    assert_eq!(on_laptop.as_deref(), Some("fern@new.example.com"));
}

#[sqlx::test]
async fn same_email_with_different_neon_id_is_separate_user(pool: PgPool) {
    let fern = sign_in(&pool, "neon-fern", "fern@example.com").await;
    sign_in(&pool, "neon-impostor", "fern@example.com").await;
    sign_in(&pool, "neon-impostor", "impostor@example.com").await;

    let on_fern = email_shown(&pool, &fern).await;
    assert_eq!(on_fern.as_deref(), Some("fern@example.com"));
}
