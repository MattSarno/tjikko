use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn refuse_other_websites(request: Request, next: Next) -> Response {
    let only_reads = request.method().is_safe();
    let from_tjikko = request
        .headers()
        .get("Sec-Fetch-Site")
        .is_some_and(|site| site == "same-origin");

    if only_reads || from_tjikko {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}
