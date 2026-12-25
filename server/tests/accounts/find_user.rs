use server::features::accounts::{SessionId, find_user, start_session};
use sqlx::PgPool;

#[sqlx::test]
async fn unknown_session_has_no_user(pool: PgPool) {
    start_session(&pool, "neon-fern", "fern@example.com")
        .await
        .unwrap();

    let made_up = SessionId::from("a".repeat(64));
    let user = find_user(&pool, &made_up).await.unwrap();
    assert!(user.is_none());
}
