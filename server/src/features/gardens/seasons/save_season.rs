use sqlx::PgConnection;

use super::season::Season;

pub async fn save_season(
    database: &mut PgConnection,
    garden_id: i64,
    season: &Season,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO seasons (garden_id, starts_on, ends_on)
         VALUES ($1, $2::text::date, $3::text::date)",
    )
    .bind(garden_id)
    .bind(season.starts_on.to_string())
    .bind(season.ends_on.to_string())
    .execute(database)
    .await?;

    Ok(())
}
