use axum::{
    Json,
    body::to_bytes,
    http::{Method, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tower::ServiceExt;

const LONGEST_NAME: usize = 80;
const TODAY: &str = "2026-12-27";
const SUMMER: Dates = Dates::new("05-15", "10-01");
const WINTER: Dates = Dates::new("10-01", "04-15");

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NewGarden<'a> {
    name: &'a str,
    growing_season: Dates,
    today: &'a str,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Garden {
    name: String,
    growing_season: SavedDates,
    seasons: [SavedDates; 1],
}

#[derive(Deserialize)]
struct Refusal {
    problem: String,
}

#[derive(Clone, Copy, Serialize)]
struct Dates {
    start: &'static str,
    end: &'static str,
}

impl Dates {
    const fn new(start: &'static str, end: &'static str) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Deserialize)]
struct SavedDates {
    start: String,
    end: String,
}

#[tokio::test]
async fn garden_comes_back_with_its_first_season() {
    let garden = created(create_garden("Backyard", SUMMER, TODAY).await).await;

    assert_eq!(garden.name, "Backyard");
    assert_dates(&garden.growing_season, "05-15", "10-01");
    assert_dates(&garden.seasons[0], "2027-05-15", "2027-10-01");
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
async fn garden_name_refuses_control_characters() {
    for name in ["Back\nyard", "Back\0yard"] {
        let response = create_garden(name, SUMMER, TODAY).await;
        assert_refused(response, "name-has-control-characters").await;
    }
}

#[tokio::test]
async fn growing_season_dates_must_exist_every_year() {
    for date in ["02-29", "04-31", "13-01", "05-00", ""] {
        let bad_start = create_garden("Backyard", Dates::new(date, "10-01"), TODAY).await;
        assert_refused(bad_start, "start-not-allowed").await;

        let bad_end = create_garden("Backyard", Dates::new("01-15", date), TODAY).await;
        assert_refused(bad_end, "end-not-allowed").await;
    }
}

#[tokio::test]
async fn growing_season_cannot_start_and_end_on_same_day() {
    let response = create_garden("Backyard", Dates::new("05-15", "05-15"), TODAY).await;

    assert_refused(response, "dates-are-the-same").await;
}

#[tokio::test]
async fn today_must_be_a_real_date() {
    for today in ["", "2027-02-29", "1999-12-31", "9999-01-01"] {
        let response = create_garden("Backyard", SUMMER, today).await;
        assert_refused(response, "today-not-allowed").await;
    }
}

#[tokio::test]
async fn request_over_4_kb_is_refused() {
    let huge_name = "a".repeat(4 * 1024);
    let response = create_garden(&huge_name, SUMMER, TODAY).await;

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

async fn create_garden(name: &str, growing_season: Dates, today: &str) -> Response {
    let unreachable_database = PgPool::connect_lazy("postgres://localhost:1/unused").unwrap();
    let app = server::app(
        unreachable_database,
        "http://localhost:5173".to_string(),
        "http://localhost:1/unused".to_string(),
        None,
    );

    let garden = Json(NewGarden {
        name,
        growing_season,
        today,
    });
    let (parts, body) = garden.into_response().into_parts();

    let mut request = axum::extract::Request::new(body);
    *request.method_mut() = Method::POST;
    *request.uri_mut() = "/api/gardens".parse().unwrap();
    *request.headers_mut() = parts.headers;
    request
        .headers_mut()
        .insert("Sec-Fetch-Site", "same-origin".parse().unwrap());

    app.oneshot(request).await.unwrap()
}

async fn created(response: Response) -> Garden {
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

async fn assert_first_season(growing_season: Dates, today: &str, (start, end): (&str, &str)) {
    let garden = created(create_garden("Backyard", growing_season, today).await).await;

    assert_dates(&garden.seasons[0], start, end);
}

async fn assert_refused(response: Response, problem: &str) {
    assert_eq!(response.status(), StatusCode::BAD_REQUEST, "for {problem}");

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let refusal: Refusal = Json::from_bytes(&body).unwrap().0;
    assert_eq!(refusal.problem, problem);
}

#[track_caller]
fn assert_dates(dates: &SavedDates, start: &str, end: &str) {
    assert_eq!((dates.start.as_str(), dates.end.as_str()), (start, end));
}
