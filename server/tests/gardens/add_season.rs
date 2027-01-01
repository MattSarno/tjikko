use std::borrow::Cow;

use axum::{
    Json,
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE},
    },
    response::Response,
};
use serde::{Deserialize, de::DeserializeOwned};
use server::features::time::Clock;
use sqlx::PgPool;

use crate::browser::{break_table, send_at, send_on, sign_in, sign_out};

const SUMMER: GrowingSeason = GrowingSeason {
    start: "05-15",
    end: "10-01",
};
const WINTER: GrowingSeason = GrowingSeason {
    start: "10-01",
    end: "04-05",
};

const SUMMER_2027: Season = Season::new("2027-05-15", "2027-10-01");
const SUMMER_2028: Season = Season::new("2028-05-15", "2028-10-01");
const SUMMER_2029: Season = Season::new("2029-05-15", "2029-10-01");
const SUMMER_2030: Season = Season::new("2030-05-15", "2030-10-01");

const JULY_2027: &str = "2027-07-15";
const DAY_BEFORE_SUMMER_2028: &str = "2028-05-14";
const FIRST_DAY_OF_SUMMER_2028: &str = "2028-05-15";

const DENVER: &str = "-360";

const RIDICULOUS_AMOUNT: usize = 20;

struct GrowingSeason {
    start: &'static str,
    end: &'static str,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Seasons {
    seasons: Vec<Season>,
    next: Option<Season>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Season {
    starts_on: Cow<'static, str>,
    ends_on: Cow<'static, str>,
}

impl Season {
    const fn new(starts_on: &'static str, ends_on: &'static str) -> Self {
        Self {
            starts_on: Cow::Borrowed(starts_on),
            ends_on: Cow::Borrowed(ends_on),
        }
    }
}

#[derive(Deserialize)]
struct SeasonsToday {
    today: String,
}

#[derive(Deserialize)]
struct SavedGarden {
    id: i64,
}

#[derive(Deserialize)]
struct Refusal {
    problem: String,
}

#[sqlx::test]
async fn gardener_adds_their_next_season(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    let before = seasons(&pool, &fern, garden, JULY_2027).await;
    assert_eq!(before.seasons, [SUMMER_2027]);
    assert_eq!(before.next.unwrap(), SUMMER_2028);

    let added = loaded(add_season(&pool, &fern, garden, SUMMER_2028, JULY_2027).await).await;
    assert_eq!(added.seasons, [SUMMER_2027, SUMMER_2028]);
    assert_eq!(seasons(&pool, &fern, garden, JULY_2027).await, added);
}

#[sqlx::test]
async fn seasons_come_with_the_gardeners_date(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    let request = Request::get(format!("/api/gardens/{garden}/seasons"))
        .header(COOKIE, fern)
        .header("Minutes-From-UTC", DENVER)
        .body(Body::empty())
        .unwrap();
    let already_october_2_in_utc = Clock::stopped_at("2027-10-02", 5).unwrap();
    let response = send_at(already_october_2_in_utc, &pool, request).await;

    assert_eq!(read::<SeasonsToday>(response).await.today, "2027-10-01");
}

#[sqlx::test]
async fn break_skips_to_season_not_over_yet(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let summer = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    for (today, expected) in [
        ("2029-07-15", SUMMER_2029),
        ("2029-10-01", SUMMER_2029),
        ("2029-10-02", SUMMER_2030),
    ] {
        let next = seasons(&pool, &fern, summer, today).await.next.unwrap();
        assert_eq!(next, expected, "on {today}");
    }

    let basil = sign_in(&pool, "basil").await;
    let winter = create_garden(&pool, &basil, WINTER, "2026-12-27").await;

    for today in ["2029-12-31", "2030-01-01"] {
        let next = seasons(&pool, &basil, winter, today).await.next.unwrap();
        assert_eq!(next, Season::new("2029-10-01", "2030-04-05"), "on {today}");
    }
}

#[sqlx::test]
async fn missing_current_season_is_offered_first(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    let day_after_summer_2029 = "2029-10-02";
    loaded(add_season(&pool, &fern, garden, SUMMER_2030, day_after_summer_2029).await).await;

    let last_day_of_summer_2029 = "2029-10-01";
    let offered = seasons(&pool, &fern, garden, last_day_of_summer_2029).await;
    assert_eq!(offered.next.unwrap(), SUMMER_2029);
}

#[sqlx::test]
async fn seasons_cannot_be_planned_ahead_forever(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;
    let full = plan_as_far_ahead_as_allowed(&pool, &fern, garden).await;

    let one_more = summer(2027 + full.seasons.len());
    let response = add_season(&pool, &fern, garden, one_more, JULY_2027).await;

    assert_refused(response, StatusCode::CONFLICT, "too-far-ahead").await;
    assert_eq!(seasons(&pool, &fern, garden, JULY_2027).await, full);
}

#[sqlx::test]
async fn planning_ahead_cannot_skip_a_year(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    let skipping_2028 = add_season(&pool, &fern, garden, SUMMER_2029, JULY_2027).await;
    assert_refused(skipping_2028, StatusCode::CONFLICT, "too-far-ahead").await;
}

#[sqlx::test]
async fn another_season_can_be_planned_once_one_begins(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;
    let full = plan_as_far_ahead_as_allowed(&pool, &fern, garden).await;

    let waiting = seasons(&pool, &fern, garden, DAY_BEFORE_SUMMER_2028).await;
    assert_eq!(waiting.next, None);

    let begun = seasons(&pool, &fern, garden, FIRST_DAY_OF_SUMMER_2028).await;
    assert_eq!(begun.next, Some(summer(2027 + full.seasons.len())));
}

#[sqlx::test]
async fn adding_two_seasons_at_once_keeps_to_the_limit(pool: PgPool) {
    for gardener in ["fern", "basil", "sage", "clover", "ivy"] {
        let cookie = sign_in(&pool, gardener).await;
        let garden = create_garden(&pool, &cookie, SUMMER, JULY_2027).await;
        let full = plan_as_far_ahead_as_allowed(&pool, &cookie, garden).await;

        let today_with_room_for_one = FIRST_DAY_OF_SUMMER_2028;
        let next = summer(2027 + full.seasons.len());
        let one_after = summer(2028 + full.seasons.len());
        let (one, other) = tokio::join!(
            add_season(&pool, &cookie, garden, next, today_with_room_for_one),
            add_season(&pool, &cookie, garden, one_after, today_with_room_for_one),
        );

        let (added, refused) = if one.status() == StatusCode::OK {
            (one, other)
        } else {
            (other, one)
        };
        assert_refused(refused, StatusCode::CONFLICT, "too-far-ahead").await;
        assert_eq!(loaded(added).await.seasons.len(), full.seasons.len() + 1);
    }
}

#[sqlx::test]
async fn trying_again_never_adds_a_second_copy(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    let first = loaded(add_season(&pool, &fern, garden, SUMMER_2028, JULY_2027).await).await;
    let again = loaded(add_season(&pool, &fern, garden, SUMMER_2028, JULY_2027).await).await;

    assert_eq!(again, first);
    assert_eq!(count_seasons(&pool).await, 2);
}

#[sqlx::test]
async fn two_tabs_can_add_same_season_at_once(pool: PgPool) {
    for gardener in ["fern", "basil", "sage", "clover", "ivy"] {
        let cookie = sign_in(&pool, gardener).await;
        let garden = create_garden(&pool, &cookie, SUMMER, JULY_2027).await;

        let (one_tab, other_tab) = tokio::join!(
            add_season(&pool, &cookie, garden, SUMMER_2028, JULY_2027),
            add_season(&pool, &cookie, garden, SUMMER_2028, JULY_2027),
        );

        let added = loaded(one_tab).await;
        assert_eq!(added.seasons, [SUMMER_2027, SUMMER_2028]);
        assert_eq!(loaded(other_tab).await, added);
        assert_eq!(seasons(&pool, &cookie, garden, JULY_2027).await, added);
    }
}

#[sqlx::test]
async fn someone_elses_garden_looks_like_it_does_not_exist(pool: PgPool) {
    let basil = sign_in(&pool, "basil").await;
    let basils = create_garden(&pool, &basil, SUMMER, JULY_2027).await;
    let fern = sign_in(&pool, "fern").await;
    create_garden(&pool, &fern, SUMMER, JULY_2027).await;
    let missing = basils + 1000;

    for garden in [basils, missing] {
        let loading = get_seasons(&pool, &fern, garden, JULY_2027).await;
        assert_refused(loading, StatusCode::NOT_FOUND, "garden-not-found").await;

        let adding = add_season(&pool, &fern, garden, SUMMER_2028, JULY_2027).await;
        assert_refused(adding, StatusCode::NOT_FOUND, "garden-not-found").await;
    }

    assert_eq!(count_seasons(&pool).await, 2);
}

#[sqlx::test]
async fn signed_out_gardener_cannot_reach_seasons(pool: PgPool) {
    let ended = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &ended, SUMMER, JULY_2027).await;
    sign_out(&pool, &ended).await;

    let loading = get_seasons(&pool, &ended, garden, JULY_2027).await;
    assert_eq!(loading.status(), StatusCode::UNAUTHORIZED);

    let adding = add_season(&pool, &ended, garden, SUMMER_2028, JULY_2027).await;
    assert_eq!(adding.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(count_seasons(&pool).await, 1);
}

#[sqlx::test]
async fn season_must_fit_growing_season(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;

    for season in [
        Season::new("2028-05-16", "2028-10-01"),
        Season::new("2028-05-15", "2028-10-02"),
        Season::new("2028-05-15", "2029-10-01"),
    ] {
        let response = add_season(&pool, &fern, garden, season, JULY_2027).await;
        assert_refused(response, StatusCode::BAD_REQUEST, "season-not-allowed").await;
    }

    assert_eq!(count_seasons(&pool).await, 1);
}

#[sqlx::test]
async fn failure_is_reported(pool: PgPool) {
    let fern = sign_in(&pool, "fern").await;
    let garden = create_garden(&pool, &fern, SUMMER, JULY_2027).await;
    break_table(&pool, "seasons").await;

    let loading = get_seasons(&pool, &fern, garden, JULY_2027).await;
    assert_eq!(loading.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let adding = add_season(&pool, &fern, garden, SUMMER_2028, JULY_2027).await;
    assert_eq!(adding.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

async fn plan_as_far_ahead_as_allowed(pool: &PgPool, cookie: &str, garden: i64) -> Seasons {
    let mut planned = seasons(pool, cookie, garden, JULY_2027).await;

    for _ in 0..RIDICULOUS_AMOUNT {
        let Some(next) = &planned.next else {
            return planned;
        };

        let response = add_season(pool, cookie, garden, next.clone(), JULY_2027).await;
        planned = loaded(response).await;
    }

    panic!("{RIDICULOUS_AMOUNT} seasons could be planned ahead");
}

async fn create_garden(
    pool: &PgPool,
    cookie: &str,
    growing_season: GrowingSeason,
    today: &str,
) -> i64 {
    let GrowingSeason { start, end } = growing_season;
    let garden = format!(
        r#"{{
            "browserId": "93f2c5eb-03a7-4695-a3ee-c7a1b5b6d40a",
            "name": "Backyard",
            "growingSeason": {{ "start": "{start}", "end": "{end}" }}
        }}"#
    );

    let response = post(today, pool, cookie, "/api/gardens", garden).await;
    assert_eq!(response.status(), StatusCode::OK, "the garden was not made");
    read::<SavedGarden>(response).await.id
}

async fn add_season(
    pool: &PgPool,
    cookie: &str,
    garden: i64,
    season: Season,
    today: &str,
) -> Response {
    let Season { starts_on, ends_on } = season;
    let body = format!(r#"{{ "startsOn": "{starts_on}", "endsOn": "{ends_on}" }}"#);

    post(
        today,
        pool,
        cookie,
        &format!("/api/gardens/{garden}/seasons"),
        body,
    )
    .await
}

async fn post(today: &str, pool: &PgPool, cookie: &str, path: &str, body: String) -> Response {
    let request = Request::post(path)
        .header("Sec-Fetch-Site", "same-origin")
        .header(COOKIE, cookie)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap();

    send_on(today, pool, request).await
}

async fn get_seasons(pool: &PgPool, cookie: &str, garden: i64, today: &str) -> Response {
    let request = Request::get(format!("/api/gardens/{garden}/seasons"))
        .header(COOKIE, cookie)
        .body(Body::empty())
        .unwrap();

    send_on(today, pool, request).await
}

async fn seasons(pool: &PgPool, cookie: &str, garden: i64, today: &str) -> Seasons {
    loaded(get_seasons(pool, cookie, garden, today).await).await
}

async fn loaded(response: Response) -> Seasons {
    assert_eq!(response.status(), StatusCode::OK);

    read(response).await
}

async fn count_seasons(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM seasons")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn assert_refused(response: Response, status: StatusCode, problem: &str) {
    assert_eq!(response.status(), status, "for {problem}");
    assert_eq!(read::<Refusal>(response).await.problem, problem);
}

async fn read<T: DeserializeOwned>(response: Response) -> T {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    Json::from_bytes(&body).unwrap().0
}

fn summer(year: usize) -> Season {
    Season {
        starts_on: format!("{year}-05-15").into(),
        ends_on: format!("{year}-10-01").into(),
    }
}
