use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header::ORIGIN},
    middleware::Next,
    response::{IntoResponse, Response},
};

const SEC_FETCH_SITE: &str = "Sec-Fetch-Site";
const OUR_SITE: &str = "same-origin";

pub async fn refuse_other_websites(
    State(application_url): State<String>,
    request: Request,
    next: Next,
) -> Response {
    let only_reads = request.method().is_safe();

    if only_reads || is_same_origin(request.headers(), &application_url) {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

fn is_same_origin(headers: &HeaderMap, application_url: &str) -> bool {
    match headers.get(SEC_FETCH_SITE) {
        Some(site) => site == OUR_SITE,
        None => headers
            .get(ORIGIN)
            .is_some_and(|origin| origin == application_url),
    }
}
