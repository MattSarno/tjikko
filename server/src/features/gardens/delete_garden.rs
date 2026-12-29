use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

use crate::features::accounts::CurrentUser;

pub async fn delete_garden(
    CurrentUser(user): CurrentUser,
    State(pool): State<PgPool>,
    Path(garden_id): Path<i64>,
) -> StatusCode {
    match erase(&pool, user.id, garden_id).await {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(error) => {
            eprintln!("Could not delete a garden.\n{error}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

async fn erase(pool: &PgPool, user_id: i64, garden_id: i64) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;

    sqlx::query(
        "DELETE FROM seasons
         USING gardens
         WHERE seasons.garden_id = gardens.id AND gardens.id = $1 AND gardens.user_id = $2",
    )
    .bind(garden_id)
    .bind(user_id)
    .execute(&mut *transaction)
    .await?;

    sqlx::query("DELETE FROM gardens WHERE id = $1 AND user_id = $2")
        .bind(garden_id)
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;

    transaction.commit().await
}
