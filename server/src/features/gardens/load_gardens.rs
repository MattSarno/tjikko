use sqlx::PgConnection;

use super::{
    garden::{Garden, GardenName},
    growing_season::GrowingSeason,
    seasons::load_seasons,
};

#[derive(sqlx::FromRow)]
struct SavedGarden {
    id: i64,
    browser_id: String,
    name: GardenName,
    #[sqlx(flatten)]
    growing_season: GrowingSeason,
}

pub async fn load_gardens(
    database: &mut PgConnection,
    user_id: i64,
) -> Result<Vec<Garden>, sqlx::Error> {
    let saved_gardens: Vec<SavedGarden> = sqlx::query_as(
        "SELECT id, browser_id, name, growing_season_start, growing_season_end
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
            browser_id: saved.browser_id,
            name: saved.name,
            growing_season: saved.growing_season,
            seasons: load_seasons(database, saved.id).await?,
        });
    }

    Ok(gardens)
}
