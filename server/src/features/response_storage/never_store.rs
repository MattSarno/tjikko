use axum::{
    http::{HeaderValue, header::CACHE_CONTROL},
    response::Response,
};

const NEVER_STORE: &str = "no-store";

pub async fn never_store(mut response: Response) -> Response {
    let rule = HeaderValue::from_static(NEVER_STORE);
    response.headers_mut().insert(CACHE_CONTROL, rule);

    response
}
