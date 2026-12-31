use sqlx::PgConnection;

use super::{garden::Garden, growing_season::GrowingSeason};
use crate::features::seasons::Season;

#[derive(sqlx::FromRow)]
struct SavedGarden {
    id: i64,
    name: String,
    #[sqlx(flatten)]
    growing_season: GrowingSeason,
}

pub async fn load_gardens(
    database: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<Garden>, sqlx::Error> {
    let saved_gardens: Vec<SavedGarden> = sqlx::query_as(
        "SELECT id, name, growing_season_start, growing_season_end
         FROM gardens
         WHERE user_id = $1
         ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(&mut *database)
    .await?;

    let mut gardens = Vec::new();
    for saved in saved_gardens {
        gardens.push(Garden {
            id: Some(saved.id),
            name: saved.name,
            growing_season: saved.growing_season,
            seasons: load_seasons(database, saved.id).await?,
        });
    }

    Ok(gardens)
}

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
