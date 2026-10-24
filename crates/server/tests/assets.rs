//! The embedded frontend, and the policy the instance serves it under.
//!
//! Most of these drive the router in process. The last one binds a real
//! socket, because what it checks is the page as a browser receives it: the
//! markup together with the `Content-Security-Policy` header of the same
//! response.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_server::config::Config;
use eternia_server::router;
use eternia_server::router::Instance;
use http_body_util::BodyExt;
use tower::ServiceExt;

fn config_text() -> &'static str {
    r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"
"#
}

fn instance() -> Arc<Instance> {
    Arc::new(Instance::new(
        Config::parse(config_text()).expect("the fixture configuration is complete"),
    ))
}

async fn get(path: &str) -> Response {
    router(instance())
        .oneshot(
            Request::builder()
                .uri(path)
                .body(Body::empty())
                .expect("the request is well formed"),
        )
        .await
        .expect("the router answers every request")
}

async fn body_of(response: Response) -> String {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("the body is readable")
        .to_bytes();
    String::from_utf8(bytes.to_vec()).expect("the body is UTF-8")
}

#[tokio::test]
async fn root_serves_embedded_index() {
    let response = get("/").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .expect("the index declares its type"),
        "text/html; charset=utf-8"
    );

    let body = body_of(response).await;
    assert!(body.contains("<div id=\"app\"></div>"), "{body}");
}

#[tokio::test]
async fn api_paths_are_not_swallowed_by_spa_fallback() {
    let response = get("/api/there-is-no-such-endpoint").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body = body_of(response).await;
    assert!(!body.contains("<html"), "the fallback served HTML: {body}");
}

#[tokio::test]
async fn a_client_side_route_reloads_into_the_shell() {
    let response = get("/vaults/some-vault").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(body_of(response).await.contains("<div id=\"app\"></div>"));
}

/// A missing bundle must fail as a missing file. Answering it with the shell
/// would hide a broken build behind a 200 of the wrong content type.
#[tokio::test]
async fn a_missing_asset_is_not_answered_with_the_shell() {
    let response = get("/assets/index-deadbeef.js").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn every_embedded_asset_is_served_at_its_own_route() {
    for asset in eternia_server::assets::assets() {
        let response = get(asset.route).await;
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "{} is embedded but not served",
            asset.route
        );
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_TYPE)
                .expect("an embedded asset declares its type"),
            asset.content_type,
            "{}",
            asset.route
        );
    }
}

/// The page the instance serves obeys the policy served with it.
///
/// Reading `web/dist/index.html` would not prove this: the policy lives in
/// the server and the markup in the frontend build, so only a response
/// carrying both can show that a change to either one broke the other.
#[tokio::test]
async fn the_served_page_violates_nothing_in_its_own_policy() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a loopback port is available");
    let address = listener.local_addr().expect("the socket has an address");
    let server = tokio::spawn(async move {
        axum::serve(listener, router(instance()))
            .await
            .expect("the instance serves until the test ends");
    });

    let (status, policy, page) = fetch(address, "/").await;
    assert_eq!(status, 200, "the instance did not serve the page");

    for source in [
        "default-src 'self'",
        "script-src 'self'",
        "style-src 'self'",
        "img-src 'self'",
        "font-src 'self'",
    ] {
        assert!(
            policy.contains(source),
            "the policy does not restrict {source}: {policy}"
        );
    }
    assert!(
        !policy.contains("unsafe-inline") && !policy.contains("unsafe-eval"),
        "the policy excuses the page instead of constraining it: {policy}"
    );

    for (needle, violated) in [
        ("<script>", "script-src 'self' refuses an inline script"),
        ("<style", "style-src 'self' refuses an inline style"),
        (" onload=", "script-src 'self' refuses an event attribute"),
        (" onclick=", "script-src 'self' refuses an event attribute"),
        (" style=", "style-src 'self' refuses a style attribute"),
        ("data:", "no source allows a data: URI"),
        ("http://", "every source is 'self'"),
        ("https://", "every source is 'self'"),
    ] {
        assert!(
            !page.contains(needle),
            "the page contains {needle:?}, and {violated}: {page}"
        );
    }

    // The scripts the page loads are fetched too: `eval` in a bundle is a
    // runtime violation of `script-src 'self'` that the markup cannot show.
    let mut scripts = 0;
    for route in script_routes(&page) {
        let (status, _, body) = fetch(address, &route).await;
        assert_eq!(status, 200, "{route} is referenced but not served");
        assert!(
            !body.contains("eval(") && !body.contains("new Function("),
            "{route} evaluates generated code, which script-src 'self' refuses"
        );
        scripts += 1;
    }
    assert!(scripts > 0, "the page loaded no script at all: {page}");

    server.abort();
}

fn script_routes(page: &str) -> Vec<String> {
    page.split("src=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|route| route.ends_with(".js"))
        .map(str::to_string)
        .collect()
}

/// A request over a real socket, returning the status, the policy header and
/// the body. Written by hand so the server crate gains no HTTP client.
async fn fetch(address: std::net::SocketAddr, path: &str) -> (u16, String, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let mut stream = tokio::net::TcpStream::connect(address)
        .await
        .expect("the instance accepts connections");
    stream
        .write_all(format!("GET {path} HTTP/1.0\r\nHost: localhost\r\n\r\n").as_bytes())
        .await
        .expect("the request is sent");

    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .await
        .expect("the response is read to its end");
    let response = String::from_utf8_lossy(&raw).to_string();

    let (head, body) = response
        .split_once("\r\n\r\n")
        .expect("the response separates head from body");
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .expect("the status line carries a code");
    let policy = head
        .lines()
        .find(|line| {
            line.to_ascii_lowercase()
                .starts_with("content-security-policy:")
        })
        .map(|line| line.split_once(':').expect("a header has a value").1.trim())
        .unwrap_or_default()
        .to_string();

    (status, policy, body.to_string())
}
