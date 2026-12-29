use sqlx::PgPool;

use super::garden::Garden;

pub async fn save_garden(pool: &PgPool, user_id: i64, garden: &Garden) -> Result<i64, sqlx::Error> {
    let mut transaction = pool.begin().await?;

    let garden_id: i64 = sqlx::query_scalar(
        "INSERT INTO gardens (user_id, name, growing_season_start, growing_season_end)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(user_id)
    .bind(&garden.name)
    .bind(garden.growing_season.start.to_string())
    .bind(garden.growing_season.end.to_string())
    .fetch_one(&mut *transaction)
    .await?;

    for season in &garden.seasons {
        sqlx::query(
            "INSERT INTO seasons (garden_id, starts_on, ends_on)
             VALUES ($1, $2::text::date, $3::text::date)",
        )
        .bind(garden_id)
        .bind(season.start.to_string())
        .bind(season.end.to_string())
        .execute(&mut *transaction)
        .await?;
    }

    transaction.commit().await?;
    Ok(garden_id)
}
