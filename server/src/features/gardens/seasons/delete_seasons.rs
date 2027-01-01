use sqlx::PgConnection;

pub async fn delete_seasons(
    database: &mut PgConnection,
    user_id: i64,
    garden_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM seasons
         USING gardens
         WHERE seasons.garden_id = gardens.id AND gardens.id = $1 AND gardens.user_id = $2",
    )
    .bind(garden_id)
    .bind(user_id)
    .execute(database)
    .await?;

    Ok(())
}
