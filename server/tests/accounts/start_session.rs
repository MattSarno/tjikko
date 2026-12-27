use sqlx::PgPool;

use crate::browser::{email_shown, sign_in};

#[sqlx::test]
async fn first_sign_in_creates_user(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let email = email_shown(&pool, &session).await;
    assert_eq!(email.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn second_sign_in_keeps_both_sessions(pool: PgPool) {
    let laptop = sign_in(&pool, "fern-id", "fern@example.com").await;
    let phone = sign_in(&pool, "fern-id", "fern@example.com").await;
    assert_ne!(laptop, phone);

    let on_laptop = email_shown(&pool, &laptop).await;
    let on_phone = email_shown(&pool, &phone).await;
    assert_eq!(on_laptop.as_deref(), Some("fern@example.com"));
    assert_eq!(on_phone.as_deref(), Some("fern@example.com"));
}

#[sqlx::test]
async fn changed_email_keeps_same_user(pool: PgPool) {
    let laptop = sign_in(&pool, "fern-id", "fern@example.com").await;
    sign_in(&pool, "fern-id", "fern@new.example.com").await;

    let on_laptop = email_shown(&pool, &laptop).await;
    assert_eq!(on_laptop.as_deref(), Some("fern@new.example.com"));
}

#[sqlx::test]
async fn same_email_does_not_share_account(pool: PgPool) {
    let fern = sign_in(&pool, "fern-id", "fern@example.com").await;
    let impostor = sign_in(&pool, "impostor-id", "fern@example.com").await;
    sign_in(&pool, "impostor-id", "impostor@example.com").await;

    let shown_to_fern = email_shown(&pool, &fern).await;
    let shown_to_impostor = email_shown(&pool, &impostor).await;
    assert_eq!(shown_to_fern.as_deref(), Some("fern@example.com"));
    assert_eq!(shown_to_impostor.as_deref(), Some("impostor@example.com"));
}

#[sqlx::test]
async fn session_id_is_too_long_to_guess(pool: PgPool) {
    let session = sign_in(&pool, "fern-id", "fern@example.com").await;

    let random_bits = session.len() * 4;
    assert!(random_bits >= 128, "only {random_bits} random bits");
}
