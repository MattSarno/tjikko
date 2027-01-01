use std::borrow::Cow;

use axum::{
    Json,
    body::to_bytes,
    http::{HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use server::features::time::Clock;
use sqlx::PgPool;

use crate::browser::{send_at, server_clock};

const LONGEST_NAME: usize = 80;
const TODAY: &str = "2026-12-27";
const SUMMER: GrowingSeason = GrowingSeason::new("05-15", "10-01");
const WINTER: GrowingSeason = GrowingSeason::new("10-01", "04-15");

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NewGarden<'a> {
    browser_id: &'a str,
    name: &'a str,
    growing_season: GrowingSeason,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Garden {
    name: String,
    growing_season: GrowingSeason,
    seasons: [Season; 1],
}

#[derive(Deserialize)]
struct Refusal {
    problem: String,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct GrowingSeason {
    start: Cow<'static, str>,
    end: Cow<'static, str>,
}

impl GrowingSeason {
    const fn new(start: &'static str, end: &'static str) -> Self {
        Self {
            start: Cow::Borrowed(start),
            end: Cow::Borrowed(end),
        }
    }
}

#[derive(Debug, Deserialize, PartialEq)]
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

#[tokio::test]
async fn garden_comes_back_with_its_first_season() {
    let garden = created(create_garden("Backyard", SUMMER, TODAY).await).await;

    assert_eq!(garden.name, "Backyard");
    assert_eq!(garden.growing_season, SUMMER);
    assert_eq!(garden.seasons, [Season::new("2027-05-15", "2027-10-01")]);
}

#[tokio::test]
async fn first_season_is_current_or_next() {
    let year_2027 = ("2027-05-15", "2027-10-01");
    let year_2028 = ("2028-05-15", "2028-10-01");

    assert_first_season(SUMMER, "2027-05-14", year_2027).await;
    assert_first_season(SUMMER, "2027-05-15", year_2027).await;
    assert_first_season(SUMMER, "2027-10-01", year_2027).await;
    assert_first_season(SUMMER, "2027-10-02", year_2028).await;
}

#[tokio::test]
async fn first_season_can_cross_new_year() {
    let winter_2026 = ("2026-10-01", "2027-04-15");
    let winter_2027 = ("2027-10-01", "2028-04-15");

    assert_first_season(WINTER, "2026-12-31", winter_2026).await;
    assert_first_season(WINTER, "2027-01-01", winter_2026).await;
    assert_first_season(WINTER, "2027-04-15", winter_2026).await;
    assert_first_season(WINTER, "2027-04-16", winter_2027).await;
}

#[tokio::test]
async fn garden_can_be_created_on_leap_day() {
    assert_first_season(SUMMER, "2028-02-29", ("2028-05-15", "2028-10-01")).await;
}

#[tokio::test]
async fn today_is_where_the_gardener_is() {
    let summer_2027 = "2027-05-15";
    let summer_2028 = "2028-05-15";
    let october_1 = Clock::stopped_at("2027-10-01", 12).unwrap();
    let october_2 = Clock::stopped_at("2027-10-02", 5).unwrap();

    for (place, minutes_from_utc, clock, expected_start) in [
        ("Denver", Some("-420"), october_2, summer_2027),
        ("furthest behind", Some("-720"), october_2, summer_2027),
        ("too far behind", Some("-721"), october_2, summer_2028),
        ("Kiritimati", Some("840"), october_1, summer_2028),
        ("too far ahead", Some("841"), october_1, summer_2027),
        ("unknown", None, october_2, summer_2028),
        ("unreadable", Some("someday"), october_2, summer_2028),
    ] {
        let response = create_garden_from(minutes_from_utc, clock, "Backyard", SUMMER).await;
        let garden = created(response).await;
        assert_eq!(garden.seasons[0].starts_on, expected_start, "for {place}");
    }
}

#[tokio::test]
async fn garden_needs_name() {
    for name in ["", "   "] {
        let response = create_garden(name, SUMMER, TODAY).await;
        assert_refused(response, "name-missing").await;
    }
}

#[tokio::test]
async fn garden_name_has_limit() {
    let longest = "é".repeat(LONGEST_NAME);
    let garden = created(create_garden(&longest, SUMMER, TODAY).await).await;
    assert_eq!(garden.name, longest);

    let too_long = "é".repeat(LONGEST_NAME + 1);
    let response = create_garden(&too_long, SUMMER, TODAY).await;
    assert_refused(response, "name-too-long").await;
}

#[tokio::test]
async fn garden_name_can_use_special_characters() {
    for name in ["Mom's \"Garden\"", "Jardín", "🍅 <Patio> & Porch"] {
        let garden = created(create_garden(name, SUMMER, TODAY).await).await;
        assert_eq!(garden.name, name);
    }
}

#[tokio::test]
async fn garden_name_is_trimmed() {
    let garden = created(create_garden("  Mom's Garden  ", SUMMER, TODAY).await).await;

    assert_eq!(garden.name, "Mom's Garden");
}

#[tokio::test]
async fn garden_name_refuses_control_characters() {
    for name in ["Back\nyard", "Back\0yard"] {
        let response = create_garden(name, SUMMER, TODAY).await;
        assert_refused(response, "name-has-control-characters").await;
    }
}

#[tokio::test]
async fn growing_season_dates_must_exist_every_year() {
    for date in ["02-29", "04-31", "13-01", "05-00", ""] {
        let bad_start = create_garden("Backyard", GrowingSeason::new(date, "10-01"), TODAY).await;
        assert_eq!(bad_start.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let bad_end = create_garden("Backyard", GrowingSeason::new("01-15", date), TODAY).await;
        assert_eq!(bad_end.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test]
async fn growing_season_cannot_start_and_end_on_same_day() {
    let response = create_garden("Backyard", GrowingSeason::new("05-15", "05-15"), TODAY).await;

    assert_refused(response, "dates-are-the-same").await;
}

#[tokio::test]
async fn request_over_4_kb_is_refused() {
    let huge_name = "a".repeat(4 * 1024);
    let response = create_garden(&huge_name, SUMMER, TODAY).await;

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

async fn create_garden(name: &str, growing_season: GrowingSeason, today: &str) -> Response {
    create_garden_from(None, server_clock(today), name, growing_season).await
}

async fn create_garden_from(
    minutes_from_utc: Option<&'static str>,
    clock: Clock,
    name: &str,
    growing_season: GrowingSeason,
) -> Response {
    let unreachable_database = PgPool::connect_lazy("postgres://localhost:1/unused").unwrap();
    let garden = Json(NewGarden {
        browser_id: "82e1b4da-f296-4584-92dd-b690a4a5c309",
        name,
        growing_season,
    });
    let (parts, body) = garden.into_response().into_parts();

    let mut request = axum::extract::Request::new(body);
    *request.method_mut() = Method::POST;
    *request.uri_mut() = "/api/gardens".parse().unwrap();
    *request.headers_mut() = parts.headers;
    request
        .headers_mut()
        .insert("Sec-Fetch-Site", "same-origin".parse().unwrap());
    if let Some(minutes) = minutes_from_utc {
        let minutes = HeaderValue::from_static(minutes);
        request.headers_mut().insert("Minutes-From-UTC", minutes);
    }

    send_at(clock, &unreachable_database, request).await
}

async fn created(response: Response) -> Garden {
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

async fn assert_first_season(
    growing_season: GrowingSeason,
    today: &str,
    (start, end): (&'static str, &'static str),
) {
    let garden = created(create_garden("Backyard", growing_season, today).await).await;

    assert_eq!(garden.seasons, [Season::new(start, end)]);
}

async fn assert_refused(response: Response, problem: &str) {
    assert_eq!(response.status(), StatusCode::BAD_REQUEST, "for {problem}");

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let refusal: Refusal = Json::from_bytes(&body).unwrap().0;
    assert_eq!(refusal.problem, problem);
}
