use sqlx::PgConnection;

use super::garden::Garden;

pub async fn load_gardens(
    database: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<Garden>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, browser_id, name, growing_season_start, growing_season_end,
                (
                    SELECT coalesce(
                        json_agg(
                            json_build_object('startsOn', starts_on, 'endsOn', ends_on)
                            ORDER BY starts_on
                        ),
                        '[]'
                    )
                    FROM seasons
                    WHERE garden_id = gardens.id
                ) AS seasons
         FROM gardens
         WHERE user_id = $1
         ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(database)
    .await
}
