use axum::{
    extract::Request,
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{HOST, ORIGIN},
    },
    middleware::Next,
    response::{IntoResponse, Response},
};

const SEC_FETCH_SITE: &str = "Sec-Fetch-Site";
const OUR_SITE: &str = "same-origin";

pub async fn refuse_other_websites(request: Request, next: Next) -> Response {
    let only_reads = request.method().is_safe();

    if only_reads || is_same_origin(request.headers()) {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

fn is_same_origin(headers: &HeaderMap) -> bool {
    match headers.get(SEC_FETCH_SITE) {
        Some(site) => site == OUR_SITE,
        None => origin_matches_host(headers),
    }
}

fn origin_matches_host(headers: &HeaderMap) -> bool {
    let (Some(origin), Some(tjikko_host)) = (headers.get(ORIGIN), headers.get(HOST)) else {
        return false;
    };

    match read_host(origin) {
        Some(host) => host == tjikko_host,
        None => false,
    }
}

fn read_host(origin: &HeaderValue) -> Option<&str> {
    let (_scheme, host) = origin.to_str().ok()?.split_once("://")?;
    Some(host)
}
