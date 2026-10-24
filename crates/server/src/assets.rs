//! The frontend, embedded in the binary and served from this same origin
//! (ADR 0019).
//!
//! Serving the interface and the API from one origin is what lets the content
//! security policy be `'self'` throughout and the session cookie be
//! `SameSite=Strict`.

use axum::body::Body;
use axum::extract::Request;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

pub struct Asset {
    pub route: &'static str,
    pub content_type: &'static str,
    pub bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

const INDEX: &str = "/index.html";

/// Paths the single-page fallback must never answer: a mistyped endpoint has
/// to fail as an endpoint, not hand a client the HTML shell with a 200.
const API_PREFIX: &str = "/api/";

pub fn assets() -> &'static [Asset] {
    EMBEDDED
}

fn find(route: &str) -> Option<&'static Asset> {
    EMBEDDED.iter().find(|asset| asset.route == route)
}

fn serve(asset: &'static Asset) -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static(asset.content_type),
        )],
        Body::from(asset.bytes),
    )
        .into_response()
}

/// The router's fallback: a built file when one matches, otherwise the shell
/// so client-side routes survive a reload. API paths are excluded and fall
/// through to the caller's 404.
pub async fn serve_embedded(request: Request) -> Response {
    let path = request.uri().path();

    if path.starts_with(API_PREFIX) || path == "/api" {
        return not_found();
    }

    let route = if path == "/" { INDEX } else { path };
    if let Some(asset) = find(route) {
        return serve(asset);
    }

    // An asset request that missed is a missing file, not a client-side route:
    // answering it with HTML would make a bad build look like a working one.
    if route.starts_with("/assets/") {
        return not_found();
    }

    match find(INDEX) {
        Some(index) => serve(index),
        None => not_found(),
    }
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        )],
        Body::from(r#"{"message":"not found"}"#),
    )
        .into_response()
}
