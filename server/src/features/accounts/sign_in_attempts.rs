use sqlx::{PgPool, PgTransaction};

use super::{
    sign_in_limits::{ASK_FOR_CODE, Action, CountedBy, LONGEST_LIMIT, Limit},
    visitor::Visitor,
};

const REUSE_QUERY_PLAN: bool = false;

pub enum Attempt {
    Saved {
        next_wait_seconds: Option<f64>,
        used_up_everyones_limit: bool,
    },
    Limited {
        wait_seconds: f64,
    },
}

pub async fn save_unless_limited(
    pool: &PgPool,
    action: &Action,
    email: &str,
    visitor: &Visitor,
) -> Result<Attempt, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    if let Some(wait_seconds) = longest_wait(&mut transaction, action, email, visitor).await? {
        return Ok(Attempt::Limited { wait_seconds });
    }

    make_others_wait_their_turn(&mut transaction).await?;
    save_if_still_allowed(transaction, action, email, visitor).await
}

async fn make_others_wait_their_turn(
    transaction: &mut PgTransaction<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query("LOCK TABLE sign_in_attempts IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut **transaction)
        .await?;

    Ok(())
}

async fn save_if_still_allowed(
    mut transaction: PgTransaction<'_>,
    action: &Action,
    email: &str,
    visitor: &Visitor,
) -> Result<Attempt, sqlx::Error> {
    if let Some(wait_seconds) = longest_wait(&mut transaction, action, email, visitor).await? {
        return Ok(Attempt::Limited { wait_seconds });
    }

    delete_old_attempts(&mut transaction).await?;
    save_attempt(&mut transaction, action, email, visitor).await?;
    let next_wait_seconds = longest_wait(&mut transaction, action, email, visitor).await?;
    let used_up_everyones_limit =
        is_everyones_limit_used_up(&mut transaction, action, email, visitor).await?;
    transaction.commit().await?;

    Ok(Attempt::Saved {
        next_wait_seconds,
        used_up_everyones_limit,
    })
}

async fn longest_wait(
    transaction: &mut PgTransaction<'_>,
    action: &Action,
    email: &str,
    visitor: &Visitor,
) -> Result<Option<f64>, sqlx::Error> {
    let mut longest = None;
    for limit in action.limits {
        let wait = wait_for(transaction, action, limit, email, visitor).await?;
        if wait > longest {
            longest = wait;
        }
    }

    Ok(longest)
}

async fn is_everyones_limit_used_up(
    transaction: &mut PgTransaction<'_>,
    action: &Action,
    email: &str,
    visitor: &Visitor,
) -> Result<bool, sqlx::Error> {
    for limit in action.limits {
        if matches!(limit.counted_by, CountedBy::Everyone) {
            let wait = wait_for(transaction, action, limit, email, visitor).await?;
            return Ok(wait.is_some());
        }
    }

    Ok(false)
}

async fn wait_for(
    transaction: &mut PgTransaction<'_>,
    action: &Action,
    limit: &Limit,
    email: &str,
    visitor: &Visitor,
) -> Result<Option<f64>, sqlx::Error> {
    let (only_email, only_visitor, only_neighborhood) = match limit.counted_by {
        CountedBy::Email | CountedBy::Code => (Some(email), None, None),
        CountedBy::Visitor => (None, Some(&visitor.home), None),
        CountedBy::Neighborhood => (None, None, Some(&visitor.neighborhood)),
        CountedBy::Everyone => (None, None, None),
    };
    let only_since_asking = matches!(limit.counted_by, CountedBy::Code);

    let age_of_oldest_counted: Option<f64> = sqlx::query_scalar(
        "SELECT extract(epoch FROM now() - made_at)::float8
         FROM sign_in_attempts
         WHERE action = $1
           AND ($2::text IS NULL OR email = $2)
           AND ($3::text IS NULL OR visitor = $3)
           AND ($4::text IS NULL OR neighborhood = $4)
           AND (NOT $5 OR made_at >= (
               SELECT max(made_at) FROM sign_in_attempts WHERE action = $6 AND email = $2
           ))
         ORDER BY made_at DESC
         OFFSET $7
         LIMIT 1",
    )
    .bind(action.name)
    .bind(only_email)
    .bind(only_visitor)
    .bind(only_neighborhood)
    .bind(only_since_asking)
    .bind(ASK_FOR_CODE.name)
    .bind(limit.attempts - 1)
    .persistent(REUSE_QUERY_PLAN)
    .fetch_optional(&mut **transaction)
    .await?;

    let wait = age_of_oldest_counted.map(|seconds| limit.seconds - seconds);
    Ok(wait.filter(|seconds| *seconds > 0.0))
}

async fn delete_old_attempts(transaction: &mut PgTransaction<'_>) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sign_in_attempts WHERE made_at < now() - make_interval(secs => $1)")
        .bind(LONGEST_LIMIT)
        .execute(&mut **transaction)
        .await?;

    Ok(())
}

async fn save_attempt(
    transaction: &mut PgTransaction<'_>,
    action: &Action,
    email: &str,
    visitor: &Visitor,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sign_in_attempts (action, email, visitor, neighborhood)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(action.name)
    .bind(email)
    .bind(&visitor.home)
    .bind(&visitor.neighborhood)
    .execute(&mut **transaction)
    .await?;

    Ok(())
}
