//! The embedded frontend, and the policy the instance serves it under.
//!
//! Most of these drive the router in process. The last one binds a real
//! socket, because what it checks is the page as a browser receives it: the
//! markup and every asset it references, together with the
//! `Content-Security-Policy` header of the same response.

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

/// The page the instance serves, and every asset it pulls in, obey the
/// policy served with it.
///
/// Reading `web/dist/index.html` would not prove this: the policy lives in
/// the server and the markup in the frontend build, so only a response
/// carrying both can show that a change to either one broke the other. The
/// markup alone would not prove it either, since a remote script or a beacon
/// injected at runtime is visible only inside the bundle.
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

    for route in asset_routes(&page) {
        let (status, _, body) = fetch(address, &route).await;
        assert_eq!(status, 200, "{route} is referenced but not served");
        for (needle, violated) in asset_violations(&route) {
            assert!(
                !body.contains(needle),
                "{route} contains {needle:?}, and {violated}"
            );
        }
        let uris = data_uris(&body);
        assert!(
            uris.is_empty(),
            "{route} carries {uris:?}, and no source allows a data: URI"
        );
        for origin in remote_origins(&body) {
            assert!(
                ORIGINS_THAT_ARE_NEVER_FETCHED.contains(&origin.as_str()),
                "{route} names the remote origin {origin}, and every source is 'self'"
            );
        }
    }
    assert!(
        asset_routes(&page)
            .iter()
            .any(|route| route.ends_with(".js")),
        "the page loaded no script at all: {page}"
    );
    assert!(
        asset_routes(&page)
            .iter()
            .any(|route| route.ends_with(".css")),
        "the page loaded no stylesheet at all: {page}"
    );

    server.abort();
}

/// Origins that appear in the bundle as identifiers rather than as fetch
/// targets: the XML namespace URIs Vue compares element names against, and
/// the documentation link in its runtime error messages. Neither is ever
/// requested, so neither reaches the network under `connect-src 'self'`.
/// Anything else is a finding: a new entry here has to be justified by
/// reading the code that produces it.
const ORIGINS_THAT_ARE_NEVER_FETCHED: [&str; 2] = ["http://www.w3.org", "https://vuejs.org"];

fn asset_routes(page: &str) -> Vec<String> {
    page.split('"')
        .filter(|candidate| candidate.starts_with("/assets/"))
        .map(str::to_string)
        .collect()
}

/// Substrings that cannot appear innocently in an asset of this kind.
fn asset_violations(route: &str) -> Vec<(&'static str, &'static str)> {
    if route.ends_with(".css") {
        return vec![("@import", "style-src 'self' refuses an imported stylesheet")];
    }
    vec![
        ("eval(", "script-src 'self' refuses generated code"),
        ("new Function(", "script-src 'self' refuses generated code"),
    ]
}

/// Every `data:<type>/<subtype>` in a body. The scheme alone is not enough:
/// in JavaScript `data:` is an ordinary property name and occurs throughout a
/// bundle, so only the full URI form distinguishes a source from a key.
fn data_uris(body: &str) -> Vec<String> {
    body.split("data:")
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || "/.+-".contains(*c))
                .collect::<String>()
        })
        .filter(|candidate| candidate.contains('/'))
        .map(|candidate| format!("data:{candidate}"))
        .collect()
}

/// Every `scheme://host` in a body, whatever quoting surrounds it. A runtime
/// `script.src` and a `fetch` to a third party both reduce to one of these.
fn remote_origins(body: &str) -> Vec<String> {
    let mut found = Vec::new();
    for scheme in ["http://", "https://"] {
        for rest in body.split(scheme).skip(1) {
            let host: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
                .collect();
            if !host.is_empty() {
                found.push(format!("{scheme}{host}"));
            }
        }
    }
    found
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
