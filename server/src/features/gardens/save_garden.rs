use axum::{Json, extract::State};
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};

use super::{
    garden::{Garden, GardenName, can_add_season},
    garden_error::GardenError,
    growing_season::GrowingSeason,
    load_gardens::load_gardens,
    seasons::{Season, save_season},
};
use crate::features::{
    accounts::CurrentUser,
    time::{Date, MonthDay, Today},
};

const GARDENS_PER_ACCOUNT: usize = 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveGardenRequest {
    browser_id: String,
    name: String,
    growing_season: GrowingSeasonRequest,
    seasons: Option<Vec<Season>>,
}

#[derive(Deserialize)]
struct GrowingSeasonRequest {
    start: MonthDay,
    end: MonthDay,
}

pub async fn save_garden(
    user: Option<CurrentUser>,
    State(pool): State<PgPool>,
    Today(today): Today,
    Json(request): Json<SaveGardenRequest>,
) -> Result<Json<Garden>, GardenError> {
    let garden = check_garden(request, today)?;

    match user {
        Some(CurrentUser(user)) => Ok(Json(add_to_account(&pool, user.id, garden).await?)),
        None => Ok(Json(garden)),
    }
}

fn check_garden(request: SaveGardenRequest, today: Date) -> Result<Garden, GardenError> {
    let name = GardenName::new(&request.name)?;
    let GrowingSeasonRequest { start, end } = request.growing_season;
    let growing_season = GrowingSeason::new(start, end)?;

    let seasons = match request.seasons {
        None => vec![growing_season.season_for(today)],
        Some(seasons) => {
            growing_season.check_seasons(&seasons)?;
            seasons
        }
    };

    for (index, season) in seasons.iter().enumerate() {
        if !can_add_season(season, &growing_season, &seasons[..index], today) {
            return Err(GardenError::TooFarAhead);
        }
    }

    Ok(Garden {
        id: None,
        browser_id: request.browser_id,
        name,
        growing_season,
        seasons,
    })
}

async fn add_to_account(
    pool: &PgPool,
    user_id: i64,
    garden: Garden,
) -> Result<Garden, GardenError> {
    let mut transaction = pool.begin().await?;
    wait_for_other_saves(&mut transaction, user_id).await?;

    let saved_gardens = load_gardens(&mut transaction, user_id).await?;
    let account_is_full = saved_gardens.len() >= GARDENS_PER_ACCOUNT;

    for saved in saved_gardens {
        if saved.browser_id == garden.browser_id {
            return Ok(saved);
        }
    }

    if account_is_full {
        return Err(GardenError::AccountFull);
    }

    let garden_id: i64 = sqlx::query_scalar(
        "INSERT INTO gardens (user_id, browser_id, name, growing_season_start, growing_season_end)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(user_id)
    .bind(&garden.browser_id)
    .bind(&garden.name)
    .bind(garden.growing_season.start.to_string())
    .bind(garden.growing_season.end.to_string())
    .fetch_one(&mut *transaction)
    .await?;

    for season in &garden.seasons {
        save_season(&mut transaction, garden_id, season).await?;
    }

    transaction.commit().await?;

    Ok(Garden {
        id: Some(garden_id),
        ..garden
    })
}

async fn wait_for_other_saves(
    database: &mut PgConnection,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT id FROM users WHERE id = $1 FOR UPDATE")
        .bind(user_id)
        .execute(database)
        .await?;

    Ok(())
}
