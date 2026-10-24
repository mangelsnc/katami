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
                origin.is_excused(),
                "{route} reaches the remote origin {}, and every source is 'self'",
                origin.text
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
///
/// The excuse is for a bare mention. An origin reached by [`FETCHING_FORMS`]
/// is a fetch target whatever its host, so it is never excused: an
/// exfiltration to an allowlisted host is still an exfiltration.
const ORIGINS_THAT_ARE_NEVER_FETCHED: [&str; 2] = ["http://www.w3.org", "https://vuejs.org"];

/// Syntax that turns a mention of an origin into a request for it. The
/// allowlist cannot excuse an occurrence preceded by one of these.
const FETCHING_FORMS: [&str; 6] = ["fetch(", "src=", "href=", "open(", "import(", "url("];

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

/// A body reduced to the form a browser resolves, so one violation cannot
/// wear several syntaxes. Schemes are case-insensitive (RFC 3986 §3.1) and
/// `\/` is how a `/` survives inside a JavaScript or JSON string literal, so
/// `HTTPS:\/\/evil.example` and `https://evil.example` must scan alike.
/// ASCII lowercasing keeps the matchers' own needles lowercase; the cost is
/// that a reported host loses its original case, which no assertion depends
/// on.
fn as_a_browser_reads_it(body: &str) -> String {
    body.replace("\\/", "/").to_ascii_lowercase()
}

/// Every `data:` URI in a body, whatever follows the scheme. In JavaScript
/// `data:` is also an ordinary property name, so the two are told apart by
/// what precedes the occurrence (see [`opens_a_uri`]) rather than by what
/// follows it: keying on a `<type>/<subtype>` would miss `data:;base64,`,
/// which carries no media type and is a valid URI all the same.
fn data_uris(body: &str) -> Vec<String> {
    let normalised = as_a_browser_reads_it(body);
    let mut found = Vec::new();
    for (at, _) in normalised.match_indices("data:") {
        if !opens_a_uri(&normalised, at) {
            continue;
        }
        let rest: String = normalised[at + "data:".len()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || "/.+-;=,".contains(*c))
            .take(40)
            .collect();
        found.push(format!("data:{rest}"));
    }
    found
}

/// Every origin a body names, in the resolved form a browser would request.
/// A runtime `script.src`, a `fetch` to a third party, a protocol-relative
/// `//host` and a CSS `url()` all reduce to one of these.
fn remote_origins(body: &str) -> Vec<Origin> {
    let normalised = as_a_browser_reads_it(body);
    let mut found = Vec::new();
    for (at, marker) in normalised
        .match_indices("//")
        .filter(|(at, _)| opens_an_authority(&normalised, *at))
    {
        let scheme = scheme_before(&normalised, at);
        let Some(host) = host_after(&normalised[at + marker.len()..]) else {
            continue;
        };
        found.push(Origin {
            text: format!("{scheme}//{host}"),
            fetched: preceded_by_a_fetching_form(&normalised, at),
        });
    }
    found
}

/// An origin as it appears in a body, and whether that occurrence requests it.
struct Origin {
    text: String,
    fetched: bool,
}

impl Origin {
    fn is_excused(&self) -> bool {
        !self.fetched && ORIGINS_THAT_ARE_NEVER_FETCHED.contains(&self.text.as_str())
    }
}

/// Whether the `//` at `at` opens an authority rather than being a comment
/// or a doubled path separator. Either a scheme precedes it, or it sits
/// where a URL literal can begin, which is the protocol-relative form a
/// browser resolves against the page's own scheme.
fn opens_an_authority(body: &str, at: usize) -> bool {
    let before = &body[..at];
    if before.ends_with("http:") || before.ends_with("https:") {
        return true;
    }
    matches!(before.chars().last(), None | Some('"' | '\'' | '`' | '('))
}

fn scheme_before(body: &str, at: usize) -> &'static str {
    let before = &body[..at];
    if before.ends_with("http:") {
        "http:"
    } else if before.ends_with("https:") {
        "https:"
    } else {
        ""
    }
}

/// The host an authority resolves to. Anything before an `@` is userinfo, not
/// a host (RFC 3986 §3.2), so `https://vuejs.org@evil.example` is a request
/// to `evil.example` and the allowlisted name in front of it decides nothing.
fn host_after(authority: &str) -> Option<String> {
    let end = authority
        .find(['/', '?', '#', '"', '\'', '`', ')'])
        .unwrap_or(authority.len());
    let authority = &authority[..end];
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host: String = host
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .collect();
    (!host.is_empty()).then_some(host)
}

/// Whether a `data:` at `at` begins a URI rather than naming a property. A
/// property name is introduced by the punctuation of an object literal, a
/// URI by the quoting of a string or a CSS `url()`. A comma counts as the
/// former: `{data:e,data:a}` is two properties, not a URI.
fn opens_a_uri(body: &str, at: usize) -> bool {
    matches!(
        body[..at].chars().last(),
        None | Some('"' | '\'' | '`' | '(' | ' ' | '\n' | '\t')
    )
}

fn preceded_by_a_fetching_form(body: &str, at: usize) -> bool {
    let mut from = at.saturating_sub(24);
    while from < at && !body.is_char_boundary(from) {
        from += 1;
    }
    let window = &body[from..at];
    FETCHING_FORMS.iter().any(|form| {
        window
            .rfind(form)
            .is_some_and(|found| window[found + form.len()..].chars().all(is_url_framing))
    })
}

/// Characters that can sit between a fetching form and the authority it
/// reaches: the scheme, plus the quoting, whitespace and concatenation a
/// minifier leaves behind. Anything else means the form and the origin are
/// two unrelated occurrences that happened to land near each other.
fn is_url_framing(c: char) -> bool {
    matches!(c, '"' | '\'' | '`' | ' ' | '+' | '(' | ':') || c.is_ascii_alphanumeric()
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
