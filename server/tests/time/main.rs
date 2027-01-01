use server::features::time::Clock;
use sqlx::PgPool;

#[sqlx::test]
async fn server_knows_the_real_date(pool: PgPool) {
    let real_date: String =
        sqlx::query_scalar("SELECT to_char(now() AT TIME ZONE 'UTC', 'YYYY-MM-DD')")
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(Clock::Real.today(0).to_string(), real_date);
}
