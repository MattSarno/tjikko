use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use sqlx::{PgConnection, PgPool};

use super::{
    garden::Garden, garden_error::GardenError, garden_limit::can_add_another_garden,
    load_gardens::load_gardens,
};

pub enum SaveError {
    AccountFull,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for SaveError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for SaveError {
    fn into_response(self) -> Response {
        match self {
            Self::AccountFull => GardenError::AccountFull.into_response(),
            Self::Database(error) => {
                eprintln!("Could not save a garden.\n{error}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

pub async fn add_to_account(
    pool: &PgPool,
    user_id: i64,
    garden: Garden,
) -> Result<Garden, SaveError> {
    let mut transaction = pool.begin().await?;
    wait_for_other_saves(&mut transaction, user_id).await?;

    let saved_gardens = load_gardens(&mut transaction, user_id).await?;
    for saved in &saved_gardens {
        if saved.is_same_as(&garden) {
            return Ok(Garden {
                id: saved.id,
                ..garden
            });
        }
    }

    if !can_add_another_garden(&saved_gardens) {
        return Err(SaveError::AccountFull);
    }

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
