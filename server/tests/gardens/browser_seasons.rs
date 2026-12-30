use axum::{
    Json,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::browser::send;

const GARDEN: &str = r#"{
    "growingSeason": { "start": "05-15", "end": "10-01" },
    "seasons": [{ "start": "2027-05-15", "end": "2027-10-01" }],
    "today": "2027-07-15"
}"#;

const GARDEN_ADDING_2028: &str = r#"{
    "growingSeason": { "start": "05-15", "end": "10-01" },
    "seasons": [{ "start": "2027-05-15", "end": "2027-10-01" }],
    "seasonToAdd": { "start": "2028-05-15", "end": "2028-10-01" },
    "today": "2027-07-15"
}"#;

#[derive(Deserialize)]
struct Seasons {
    seasons: Vec<Season>,
    next: Option<Season>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Season {
    start: String,
    end: String,
}

#[tokio::test]
async fn browser_garden_gets_its_next_season() {
    let before = seasons_of(GARDEN).await;
    assert_eq!(before.seasons, [summer(2027)]);
    assert_eq!(before.next, Some(summer(2028)));

    let added = seasons_of(GARDEN_ADDING_2028).await;
    assert_eq!(added.seasons, [summer(2027), summer(2028)]);
}

async fn seasons_of(garden: &'static str) -> Seasons {
    let unreachable_database = PgPool::connect_lazy("postgres://localhost:1/unused").unwrap();
    let request = Request::post("/api/seasons")
        .header("Sec-Fetch-Site", "same-origin")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(garden))
        .unwrap();

    let response = send(&unreachable_database, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Json::from_bytes(&body).unwrap().0
}

fn summer(year: u32) -> Season {
    Season {
        start: format!("{year}-05-15"),
        end: format!("{year}-10-01"),
    }
}
