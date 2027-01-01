use std::time::Duration;

use axum::{
    Json,
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE},
    },
    response::Response,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::browser::{break_table, send, sign_in, sign_out};

const BACKYARD: &str = r#"{
    "browserId": "0b6f3c52-7a1e-4d0c-9a55-3e1f8c2d4b01",
    "name": "Backyard",
    "growingSeason": { "start": "10-01", "end": "04-05" }
}"#;

const PATIO: &str = r#"{
    "browserId": "1c7a4d63-8b2f-4e1d-8b66-4f2a9d3e5c02",
    "name": "Patio",
    "growingSeason": { "start": "05-15", "end": "10-01" }
}"#;

const NAMELESS: &str = r#"{
    "browserId": "2d8b5e74-9c30-4f2e-9c77-503bae4f6d03",
    "name": "",
    "growingSeason": { "start": "10-01", "end": "04-05" }
}"#;

const BACKYARD_BROWSER_ID: &str = "3e9c6f85-ad41-403f-8d88-614cbf507e04";

const BACKYARD_IN_BROWSER: &str = r#"{
    "browserId": "3e9c6f85-ad41-403f-8d88-614cbf507e04",
    "name": "Backyard",
    "growingSeason": { "start": "10-01", "end": "04-05" },
    "seasons": [{ "startsOn": "2024-10-01", "endsOn": "2025-04-05" }]
}"#;

const PATIO_IN_BROWSER: &str = r#"{
    "browserId": "4fad7096-be52-4140-9e99-725dc0618f05",
    "name": "Patio",
    "growingSeason": { "start": "05-15", "end": "10-01" },
    "seasons": [{ "startsOn": "2025-05-15", "endsOn": "2025-10-01" }]
}"#;

const NAMELESS_IN_BROWSER: &str = r#"{
    "browserId": "50be81a7-cf63-4251-8faa-836ed1729006",
    "name": "",
    "growingSeason": { "start": "10-01", "end": "04-05" },
    "seasons": [{ "startsOn": "2024-10-01", "endsOn": "2025-04-05" }]
}"#;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Garden {
    id: Option<i64>,
    browser_id: Option<String>,
    name: String,
    growing_season: GrowingSeason,
    seasons: Vec<Season>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct GrowingSeason {
    start: String,
    end: String,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Season {
    starts_on: String,
    ends_on: String,
}

#[derive(Deserialize)]
struct Refusal {
    problem: String,
}

#[sqlx::test]
async fn garden_is_saved_to_account(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;

    let created = created(create_garden(&pool, &fern, BACKYARD).await).await;
    assert!(created.id.is_some(), "the garden has no ID");

    let gardens = gardens(&pool, &fern).await;
    assert_eq!(gardens, [created]);
    assert_eq!(gardens[0].name, "Backyard");
    assert_eq!(gardens[0].growing_season, growing_season("10-01", "04-05"));
    assert_eq!(gardens[0].seasons, [season("2026-10-01", "2027-04-05")]);
}

#[sqlx::test]
async fn garden_shows_on_every_device(pool: PgPool) {
    let laptop = sign_in(&pool, "fern").await;
    let phone = sign_in(&pool, "fern").await;

    let created = created(create_garden(&pool, &laptop, BACKYARD).await).await;

    assert_eq!(gardens(&pool, &phone).await, [created]);
}

#[sqlx::test]
async fn garden_is_private(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let basil = sign_in(&pool, "basil").await;

    let patio = created(create_garden(&pool, &basil, PATIO).await).await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;

    assert_eq!(gardens(&pool, &basil).await, [patio]);
    assert_eq!(gardens(&pool, &fern).await, [backyard]);
}

#[sqlx::test]
async fn signed_out_gardener_cannot_see_gardens(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    create_garden(&pool, &fern, BACKYARD).await;
    sign_out(&pool, &fern).await;

    let response = get_gardens(&pool, &fern).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn garden_is_not_saved_after_sign_in_ends(pool: PgPool) {
    let ended = sign_in(&pool, "fern").await;
    sign_out(&pool, &ended).await;

    let garden = created(create_garden(&pool, &ended, BACKYARD).await).await;
    assert_eq!(garden.id, None);

    let fern = sign_in(&pool, "fern").await;
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn refused_garden_is_not_saved(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;

    let response = create_garden(&pool, &fern, NAMELESS).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn failed_sign_in_check_is_reported(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    pool.close().await;

    let response = create_garden(&pool, &fern, BACKYARD).await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[sqlx::test]
async fn garden_is_never_saved_without_its_season(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    break_table(&pool, "seasons").await;

    let response = create_garden(&pool, &fern, BACKYARD).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let saved: i64 = sqlx::query_scalar("SELECT count(*) FROM gardens")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(saved, 0);
}

#[sqlx::test]
async fn failed_load_is_reported(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    break_table(&pool, "gardens").await;

    let response = get_gardens(&pool, &fern).await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[sqlx::test]
async fn browser_garden_is_saved_to_account(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;

    let saved = created(save_browser_garden(&pool, &fern, BACKYARD_IN_BROWSER).await).await;
    assert!(saved.id.is_some(), "the garden has no ID");

    let gardens = gardens(&pool, &fern).await;
    assert_eq!(gardens, [saved]);
    assert_eq!(gardens[0].browser_id.as_deref(), Some(BACKYARD_BROWSER_ID));
    assert_eq!(gardens[0].name, "Backyard");
    assert_eq!(gardens[0].growing_season, growing_season("10-01", "04-05"));
    assert_eq!(gardens[0].seasons, [season("2024-10-01", "2025-04-05")]);
}

#[sqlx::test]
async fn browser_garden_brings_all_its_seasons(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = with_seasons(&[("2024-10-01", "2025-04-05"), ("2026-10-01", "2027-04-05")]);

    let saved = created(save_browser_garden(&pool, &fern, &garden).await).await;

    let gardens = gardens(&pool, &fern).await;
    assert_eq!(gardens, [saved]);
    assert_eq!(
        gardens[0].seasons,
        [
            season("2024-10-01", "2025-04-05"),
            season("2026-10-01", "2027-04-05")
        ]
    );
}

#[sqlx::test]
async fn trying_again_never_saves_a_second_copy(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let first = created(save_browser_garden(&pool, &fern, PATIO_IN_BROWSER).await).await;
    let again = created(save_browser_garden(&pool, &fern, PATIO_IN_BROWSER).await).await;
    assert_eq!(again, first);
    assert_eq!(gardens(&pool, &fern).await, [first]);

    let basil = sign_in(&pool, "basil").await;
    let first = created(create_garden(&pool, &basil, PATIO).await).await;
    let again = created(create_garden(&pool, &basil, PATIO).await).await;
    assert_eq!(again, first);
    assert_eq!(gardens(&pool, &basil).await, [first]);
}

#[sqlx::test]
async fn outdated_copy_is_still_the_same_garden(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let latest = with_seasons(&[("2024-10-01", "2025-04-05"), ("2026-10-01", "2027-04-05")]);
    let saved = created(save_browser_garden(&pool, &fern, &latest).await).await;

    let outdated = with_seasons(&[("2024-10-01", "2025-04-05")]);
    let again = created(save_browser_garden(&pool, &fern, &outdated).await).await;

    assert_eq!(again, saved);
    assert_eq!(gardens(&pool, &fern).await, [saved]);
}

#[sqlx::test]
async fn full_account_refuses_another_garden(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let backyard = created(save_browser_garden(&pool, &fern, BACKYARD_IN_BROWSER).await).await;

    let patio = save_browser_garden(&pool, &fern, PATIO_IN_BROWSER).await;
    assert_refused(patio, StatusCode::CONFLICT, "account-full").await;

    let lookalike =
        BACKYARD_IN_BROWSER.replace(BACKYARD_BROWSER_ID, "71d0a3c9-e185-4473-81cc-a58ff394b208");
    let response = save_browser_garden(&pool, &fern, &lookalike).await;
    assert_refused(response, StatusCode::CONFLICT, "account-full").await;

    assert_eq!(gardens(&pool, &fern).await, [backyard]);
}

#[sqlx::test]
async fn saving_two_gardens_at_once_keeps_one(pool: PgPool) {
    for gardener in ["fern", "basil", "sage", "clover", "ivy"] {
        let cookie = sign_in(&pool, gardener).await;

        let (backyard, patio) = tokio::join!(
            save_browser_garden(&pool, &cookie, BACKYARD_IN_BROWSER),
            create_garden(&pool, &cookie, PATIO),
        );

        let (saved, refused) = if backyard.status() == StatusCode::OK {
            (backyard, patio)
        } else {
            (patio, backyard)
        };
        assert_refused(refused, StatusCode::CONFLICT, "account-full").await;
        assert_eq!(gardens(&pool, &cookie).await, [created(saved).await]);
    }
}

#[sqlx::test]
async fn two_tabs_can_save_same_garden_at_once(pool: PgPool) {
    for gardener in ["fern", "basil", "sage", "clover", "ivy"] {
        let cookie = sign_in(&pool, gardener).await;

        let (one_tab, other_tab) = tokio::join!(
            save_browser_garden(&pool, &cookie, BACKYARD_IN_BROWSER),
            save_browser_garden(&pool, &cookie, BACKYARD_IN_BROWSER),
        );

        let saved = created(one_tab).await;
        assert_eq!(created(other_tab).await, saved);
        assert_eq!(gardens(&pool, &cookie).await, [saved]);
    }
}

#[sqlx::test]
async fn signed_out_browser_garden_stays_in_browser(pool: PgPool) {
    let ended = sign_in(&pool, "fern").await;
    sign_out(&pool, &ended).await;

    let garden = created(save_browser_garden(&pool, &ended, BACKYARD_IN_BROWSER).await).await;
    assert_eq!(garden.id, None);
    assert_eq!(garden.browser_id.as_deref(), Some(BACKYARD_BROWSER_ID));

    let fern = sign_in(&pool, "fern").await;
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn browser_garden_cannot_claim_someone_elses(pool: PgPool) {
    let basil = sign_in(&pool, "basil").await;
    let basils = created(save_browser_garden(&pool, &basil, BACKYARD_IN_BROWSER).await).await;
    let stolen_id = basils.id.unwrap();

    let fern = sign_in(&pool, "fern").await;
    let claiming = BACKYARD_IN_BROWSER.replacen('{', &format!(r#"{{ "id": {stolen_id},"#), 1);
    let ferns = created(save_browser_garden(&pool, &fern, &claiming).await).await;

    assert_ne!(ferns.id, Some(stolen_id));
    assert_eq!(gardens(&pool, &fern).await, [ferns]);
    assert_eq!(gardens(&pool, &basil).await, [basils]);
}

#[sqlx::test]
async fn browser_garden_season_must_fit_growing_season(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let season = r#"{ "startsOn": "2024-10-01", "endsOn": "2025-04-05" }"#;

    for seasons in [
        "",
        &format!("{season}, {season}"),
        r#"{ "startsOn": "2024-10-02", "endsOn": "2025-04-05" }"#,
        r#"{ "startsOn": "2023-10-01", "endsOn": "2025-04-05" }"#,
        r#"{ "startsOn": "1998-10-01", "endsOn": "1999-04-05" }"#,
    ] {
        let garden = BACKYARD_IN_BROWSER.replace(season, seasons);
        let response = save_browser_garden(&pool, &fern, &garden).await;
        assert_refused(response, StatusCode::BAD_REQUEST, "season-not-allowed").await;
    }

    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn every_browser_season_is_checked(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let first = ("2024-10-01", "2025-04-05");
    let second = ("2025-10-01", "2026-04-05");
    let misfit = ("2025-10-02", "2026-04-05");

    for seasons in [[first, misfit], [second, first]] {
        let response = save_browser_garden(&pool, &fern, &with_seasons(&seasons)).await;
        assert_refused(response, StatusCode::BAD_REQUEST, "season-not-allowed").await;
    }

    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn browser_garden_cannot_bring_too_many_seasons(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let current = ("2026-10-01", "2027-04-05");
    let next = ("2027-10-01", "2028-04-05");

    let mut far_ahead = Vec::new();
    for year in 2027..2047 {
        far_ahead.push((format!("{year}-10-01"), format!("{}-04-05", year + 1)));
    }
    let mut too_many = vec![current];
    for (start, end) in &far_ahead {
        too_many.push((start, end));
    }

    let refused = save_browser_garden(&pool, &fern, &with_seasons(&too_many)).await;
    assert_refused(refused, StatusCode::CONFLICT, "too-far-ahead").await;
    assert_eq!(gardens(&pool, &fern).await, []);

    let allowed = save_browser_garden(&pool, &fern, &with_seasons(&[current, next])).await;
    assert_eq!(created(allowed).await.seasons.len(), 2);
}

#[sqlx::test]
async fn garden_without_browser_id_is_refused(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = BACKYARD_IN_BROWSER.replace("browserId", "somethingElse");

    let response = save_browser_garden(&pool, &fern, &garden).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn refused_browser_garden_is_not_saved(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;

    let response = save_browser_garden(&pool, &fern, NAMELESS_IN_BROWSER).await;

    assert_refused(response, StatusCode::BAD_REQUEST, "name-missing").await;
    assert_eq!(gardens(&pool, &fern).await, []);
}

#[sqlx::test]
async fn deleted_garden_is_erased(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let basil = sign_in(&pool, "basil").await;
    let patio = created(create_garden(&pool, &basil, PATIO).await).await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;

    let response = delete_garden(&pool, &fern, &backyard).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(gardens(&pool, &fern).await, []);
    assert_eq!(gardens(&pool, &basil).await, [patio]);
    assert_eq!(count_rows(&pool, "gardens").await, 1);
    assert_eq!(count_rows(&pool, "seasons").await, 1);
}

#[sqlx::test]
async fn garden_never_loads_half_deleted(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;

    let mut other_device = pool.begin().await.unwrap();
    sqlx::raw_sql(
        "LOCK TABLE seasons;
         DELETE FROM seasons;
         DELETE FROM gardens;",
    )
    .execute(&mut *other_device)
    .await
    .unwrap();

    let (loaded, ()) = tokio::join!(gardens(&pool, &fern), async {
        wait_until_something_is_blocked(&pool).await;
        other_device.commit().await.unwrap();
    });

    assert!(loaded.is_empty() || loaded == [backyard], "{loaded:?}");
}

#[sqlx::test]
async fn late_delete_keeps_new_garden(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;

    delete_garden(&pool, &fern, &backyard).await;
    let patio = created(create_garden(&pool, &fern, PATIO).await).await;

    let response = delete_garden(&pool, &fern, &backyard).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(gardens(&pool, &fern).await, [patio]);
}

#[sqlx::test]
async fn deleting_twice_is_fine(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;

    delete_garden(&pool, &fern, &backyard).await;
    let response = delete_garden(&pool, &fern, &backyard).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn someone_elses_garden_cannot_be_deleted(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let basil = sign_in(&pool, "basil").await;
    let patio = created(create_garden(&pool, &basil, PATIO).await).await;

    let response = delete_garden(&pool, &fern, &patio).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(gardens(&pool, &basil).await, [patio]);
}

#[sqlx::test]
async fn signed_out_gardener_cannot_delete_garden(pool: PgPool) {
    let ended = sign_in(&pool, "fern").await;
    let backyard = created(create_garden(&pool, &ended, BACKYARD).await).await;
    sign_out(&pool, &ended).await;

    let response = delete_garden(&pool, &ended, &backyard).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let fern = sign_in(&pool, "fern").await;
    assert_eq!(gardens(&pool, &fern).await, [backyard]);
}

#[sqlx::test]
async fn failed_delete_keeps_whole_garden(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let backyard = created(create_garden(&pool, &fern, BACKYARD).await).await;
    refuse_deleting_gardens(&pool).await;

    let response = delete_garden(&pool, &fern, &backyard).await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(gardens(&pool, &fern).await, [backyard]);
}

async fn refuse_deleting_gardens(pool: &PgPool) {
    sqlx::raw_sql(
        "CREATE FUNCTION refuse() RETURNS trigger LANGUAGE plpgsql
             AS $$ BEGIN RAISE EXCEPTION 'refused'; END $$;
         CREATE TRIGGER refuse BEFORE DELETE ON gardens
             FOR EACH ROW EXECUTE FUNCTION refuse();",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn wait_until_something_is_blocked(pool: &PgPool) {
    for _ in 1..=500 {
        let is_blocked: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'
             )",
        )
        .fetch_one(pool)
        .await
        .unwrap();

        if is_blocked {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    panic!("nothing was blocked");
}

async fn count_rows(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn create_garden(pool: &PgPool, cookie: &str, garden: &'static str) -> Response {
    let request = Request::post("/api/gardens")
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(garden))
        .unwrap();

    send(pool, request).await
}

async fn save_browser_garden(pool: &PgPool, cookie: &str, garden: &str) -> Response {
    let request = Request::post("/api/gardens")
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(garden.to_string()))
        .unwrap();

    send(pool, request).await
}

async fn delete_garden(pool: &PgPool, cookie: &str, garden: &Garden) -> Response {
    let garden_id = garden.id.unwrap();
    let request = Request::delete(format!("/api/gardens/{garden_id}"))
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    send(pool, request).await
}

async fn get_gardens(pool: &PgPool, cookie: &str) -> Response {
    let request = Request::get("/api/gardens")
        .header(COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    send(pool, request).await
}

async fn created(response: Response) -> Garden {
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

async fn gardens(pool: &PgPool, cookie: &str) -> Vec<Garden> {
    let response = get_gardens(pool, cookie).await;
    assert_eq!(response.status(), StatusCode::OK, "gardens did not load");

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

async fn assert_refused(response: Response, status: StatusCode, problem: &str) {
    assert_eq!(response.status(), status, "for {problem}");

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let refusal: Refusal = Json::from_bytes(&body).unwrap().0;
    assert_eq!(refusal.problem, problem);
}

fn with_seasons(seasons: &[(&str, &str)]) -> String {
    let mut all = Vec::new();
    for (starts_on, ends_on) in seasons {
        all.push(format!(
            r#"{{ "startsOn": "{starts_on}", "endsOn": "{ends_on}" }}"#
        ));
    }

    BACKYARD_IN_BROWSER.replace(
        r#"{ "startsOn": "2024-10-01", "endsOn": "2025-04-05" }"#,
        &all.join(", "),
    )
}

fn growing_season(start: &str, end: &str) -> GrowingSeason {
    GrowingSeason {
        start: start.to_string(),
        end: end.to_string(),
    }
}

fn season(starts_on: &str, ends_on: &str) -> Season {
    Season {
        starts_on: starts_on.to_string(),
        ends_on: ends_on.to_string(),
    }
}
