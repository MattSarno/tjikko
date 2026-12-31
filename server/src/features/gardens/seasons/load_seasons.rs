use sqlx::PgConnection;

use super::season::Season;

pub async fn load_seasons(
    database: &mut PgConnection,
    garden_id: i64,
) -> Result<Vec<Season>, sqlx::Error> {
    sqlx::query_as(
        "SELECT to_char(starts_on, 'YYYY-MM-DD') AS starts_on,
                to_char(ends_on, 'YYYY-MM-DD') AS ends_on
         FROM seasons
         WHERE garden_id = $1
         ORDER BY seasons.starts_on",
    )
    .bind(garden_id)
    .fetch_all(database)
    .await
}
