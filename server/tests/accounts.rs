use server::features::accounts::{find_user, start_session};
use sqlx::PgPool;

#[sqlx::test]
async fn first_sign_in_creates_user(pool: PgPool) {
    let session = start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();

    let user = find_user(&pool, &session).await.unwrap().unwrap();
    assert_eq!(user.email, "fern@example.com");
}

#[sqlx::test]
async fn second_sign_in_keeps_both_sessions(pool: PgPool) {
    let laptop = start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();
    let phone = start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();

    let on_laptop = find_user(&pool, &laptop).await.unwrap().unwrap();
    let on_phone = find_user(&pool, &phone).await.unwrap().unwrap();
    assert_eq!(on_laptop.id, on_phone.id);
    assert_ne!(laptop, phone);
}

#[sqlx::test]
async fn unknown_session_has_no_user(pool: PgPool) {
    start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();

    let made_up = "a".repeat(64);
    let user = find_user(&pool, &made_up).await.unwrap();
    assert!(user.is_none());
}

#[sqlx::test]
async fn stored_hash_cannot_sign_in(pool: PgPool) {
    start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();

    let (as_hex, as_text): (String, String) =
        sqlx::query_as("SELECT encode(id_hash, 'hex'), encode(id_hash, 'escape') FROM sessions")
            .fetch_one(&pool)
            .await
            .unwrap();

    assert!(find_user(&pool, &as_hex).await.unwrap().is_none());
    assert!(find_user(&pool, &as_text).await.unwrap().is_none());
}

#[sqlx::test]
async fn same_email_with_different_neon_id_is_separate_user(pool: PgPool) {
    let fern = start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();
    let impostor = start_session(&pool, "neon-impostor", "fern@example.com")
        .await
        .unwrap();

    let fern = find_user(&pool, &fern).await.unwrap().unwrap();
    let impostor = find_user(&pool, &impostor).await.unwrap().unwrap();
    assert_ne!(fern.id, impostor.id);
}

#[sqlx::test]
async fn changed_email_keeps_same_user(pool: PgPool) {
    let before = start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();
    let before = find_user(&pool, &before).await.unwrap().unwrap();

    let after = start_session(&pool, "neon-fern", "fern@new.example.com")
        .await
        .unwrap();
    let after = find_user(&pool, &after).await.unwrap().unwrap();

    assert_eq!(before.id, after.id);
    assert_eq!(after.email, "fern@new.example.com");
}
