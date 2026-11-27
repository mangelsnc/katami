//! The HTTP boundary, driven in process. No socket is ever opened: the router
//! is called as the tower service it is.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_server::config::Config;
use eternia_server::router::Instance;
use eternia_server::throttle::{PinnedClock, MAX_FAILURES, WINDOW};
use eternia_server::{router, COOKIE_NAME};
use http_body_util::BodyExt;
use tower::ServiceExt;

const USERNAME: &str = "owner";
const PASSWORD: &str = "a-password-only-the-owner-knows";

fn config_text() -> String {
    format!(
        r#"
ownerUsername = "{USERNAME}"
ownerPassword = "{PASSWORD}"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"
"#
    )
}

fn instance() -> Arc<Instance> {
    Arc::new(Instance::new(
        Config::parse(&config_text()).expect("the fixture configuration is complete"),
    ))
}

async fn send(instance: &Arc<Instance>, request: Request<Body>) -> Response {
    captured();
    router(Arc::clone(instance))
        .oneshot(request)
        .await
        .expect("the router answers every request")
}

fn login_request(username: &str, password: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/api/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(
            r#"{{"username":"{username}","password":"{password}"}}"#
        )))
        .expect("the login request is well formed")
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

fn set_cookie(response: &Response) -> String {
    response
        .headers()
        .get(header::SET_COOKIE)
        .expect("a successful login sets a cookie")
        .to_str()
        .expect("the cookie is ASCII")
        .to_string()
}

#[tokio::test]
async fn login_sets_strict_http_only_session_cookie() {
    let instance = instance();
    let response = send(&instance, login_request(USERNAME, PASSWORD)).await;

    assert_eq!(response.status(), StatusCode::OK);
    let cookie = set_cookie(&response);
    assert!(cookie.starts_with(&format!("{COOKIE_NAME}=")), "{cookie}");
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("SameSite=Strict"), "{cookie}");
    assert!(cookie.contains("Secure"), "{cookie}");

    let token = cookie
        .split(';')
        .next()
        .and_then(|pair| pair.split_once('='))
        .map(|(_, value)| value)
        .expect("the cookie carries a token");
    assert!(
        token.len() >= 32,
        "a session token of {} chars",
        token.len()
    );
}

#[tokio::test]
async fn a_cookie_served_over_plain_http_is_not_marked_secure() {
    let config = Config::parse(&config_text().replace("https://", "http://"))
        .expect("the fixture configuration is complete");
    let instance = Arc::new(Instance::new(config));

    let response = send(&instance, login_request(USERNAME, PASSWORD)).await;

    let cookie = set_cookie(&response);
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(!cookie.contains("Secure"), "{cookie}");
}

#[tokio::test]
async fn wrong_user_and_wrong_password_answer_alike() {
    let instance = instance();

    let wrong_user = send(&instance, login_request("intruder", PASSWORD)).await;
    let wrong_password = send(&instance, login_request(USERNAME, "guessing")).await;

    assert_eq!(wrong_user.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(wrong_user.status(), wrong_password.status());
    assert_eq!(
        wrong_user.headers(),
        wrong_password.headers(),
        "a differing header would say which half was wrong"
    );
    assert_eq!(body_of(wrong_user).await, body_of(wrong_password).await);
}

#[tokio::test]
async fn owner_api_requires_session() {
    let instance = instance();

    let anonymous = send(
        &instance,
        Request::builder()
            .uri("/api/owner/session")
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let cookie = set_cookie(&send(&instance, login_request(USERNAME, PASSWORD)).await);
    let pair = cookie.split(';').next().expect("the cookie has a pair");

    let with_session = send(
        &instance,
        Request::builder()
            .uri("/api/owner/session")
            .header(header::COOKIE, pair)
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(with_session.status(), StatusCode::OK);

    let forged = send(
        &instance,
        Request::builder()
            .uri("/api/owner/session")
            .header(header::COOKIE, format!("{COOKIE_NAME}={}", "0".repeat(64)))
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(forged.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn logout_closes_the_session_it_was_given() {
    let instance = instance();
    let cookie = set_cookie(&send(&instance, login_request(USERNAME, PASSWORD)).await);
    let pair = cookie
        .split(';')
        .next()
        .expect("the cookie has a pair")
        .to_string();

    let logout = send(
        &instance,
        Request::builder()
            .method("POST")
            .uri("/api/logout")
            .header(header::COOKIE, pair.clone())
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(logout.status(), StatusCode::OK);

    let after = send(
        &instance,
        Request::builder()
            .uri("/api/owner/session")
            .header(header::COOKIE, pair)
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(after.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn repeated_failed_logins_are_throttled() {
    let clock = Arc::new(PinnedClock::default());
    let instance = Arc::new(Instance::with_clock(
        Config::parse(&config_text()).expect("the fixture configuration is complete"),
        Arc::clone(&clock) as Arc<_>,
    ));

    for _ in 0..MAX_FAILURES {
        let refused = send(&instance, login_request(USERNAME, "guessing")).await;
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    }

    let right_password = send(&instance, login_request(USERNAME, PASSWORD)).await;
    assert_eq!(
        right_password.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "the throttle must refuse even a correct password"
    );
    assert!(right_password.headers().get(header::SET_COOKIE).is_none());

    clock.advance(WINDOW + Duration::from_secs(1));

    let after_the_window = send(&instance, login_request(USERNAME, PASSWORD)).await;
    assert_eq!(after_the_window.status(), StatusCode::OK);
}

fn pinned_instance() -> (Arc<PinnedClock>, Arc<Instance>) {
    let clock = Arc::new(PinnedClock::default());
    let instance = Arc::new(Instance::with_clock(
        Config::parse(&config_text()).expect("the fixture configuration is complete"),
        Arc::clone(&clock) as Arc<_>,
    ));
    (clock, instance)
}

/// The limits a refused login reports, as (maxFailures, windowSeconds).
fn limits_in(body: &str) -> (u64, u64) {
    let body: serde_json::Value = serde_json::from_str(body).expect("a refusal is JSON");
    let number = |key: &str| {
        body[key]
            .as_u64()
            .unwrap_or_else(|| panic!("the refusal reports no {key}: {body}"))
    };
    (number("maxFailures"), number("windowSeconds"))
}

#[tokio::test]
async fn refused_login_reports_the_limits_it_enforces() {
    let probe = send(&instance(), login_request(USERNAME, "guessing")).await;
    assert_eq!(probe.status(), StatusCode::UNAUTHORIZED);
    let (max_failures, window_seconds) = limits_in(&body_of(probe).await);
    assert!(max_failures > 0 && window_seconds > 0);

    let (_, below_the_limit) = pinned_instance();
    for _ in 1..max_failures {
        let refused = send(&below_the_limit, login_request(USERNAME, "guessing")).await;
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            limits_in(&body_of(refused).await),
            (max_failures, window_seconds)
        );
    }
    let admitted = send(&below_the_limit, login_request(USERNAME, PASSWORD)).await;
    assert_eq!(
        admitted.status(),
        StatusCode::OK,
        "{} failures are fewer than the {max_failures} reported",
        max_failures - 1
    );

    let (clock, at_the_limit) = pinned_instance();
    for _ in 0..max_failures {
        let refused = send(&at_the_limit, login_request(USERNAME, "guessing")).await;
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    }
    let throttled = send(&at_the_limit, login_request(USERNAME, PASSWORD)).await;
    assert_eq!(
        throttled.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "{max_failures} failures reach the reported limit"
    );
    assert!(throttled.headers().get(header::SET_COOKIE).is_none());

    clock.advance(Duration::from_secs(window_seconds - 1));
    let inside_the_window = send(&at_the_limit, login_request(USERNAME, PASSWORD)).await;
    assert_eq!(
        inside_the_window.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "{} seconds is inside the reported {window_seconds}-second window",
        window_seconds - 1
    );
    assert!(inside_the_window
        .headers()
        .get(header::SET_COOKIE)
        .is_none());

    clock.advance(Duration::from_secs(1));
    let after_the_window = send(&at_the_limit, login_request(USERNAME, PASSWORD)).await;
    assert_eq!(
        after_the_window.status(),
        StatusCode::OK,
        "the reported {window_seconds}-second window has passed"
    );
}

#[tokio::test]
async fn a_throttled_login_answers_429_whatever_the_credentials() {
    let (_, instance) = pinned_instance();

    let wrong_user = send(&instance, login_request("intruder", PASSWORD)).await;
    let wrong_password = send(&instance, login_request(USERNAME, "guessing")).await;
    assert_eq!(wrong_user.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(wrong_password.status(), StatusCode::UNAUTHORIZED);
    let wrong_user_body = body_of(wrong_user).await;
    assert_eq!(wrong_user_body, body_of(wrong_password).await);
    let limits = limits_in(&wrong_user_body);

    for _ in 2..limits.0 {
        let refused = send(&instance, login_request(USERNAME, "guessing")).await;
        assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
    }

    let right = send(&instance, login_request(USERNAME, PASSWORD)).await;
    let wrong = send(&instance, login_request(USERNAME, "guessing")).await;
    for response in [&right, &wrong] {
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(response.headers().get(header::SET_COOKIE).is_none());
    }
    let right_body = body_of(right).await;
    assert_eq!(
        right_body,
        body_of(wrong).await,
        "a throttled answer must say nothing about the credentials"
    );
    assert_eq!(limits_in(&right_body), limits);
}

#[tokio::test]
async fn every_response_carries_self_only_csp() {
    let instance = instance();

    let responses = vec![
        send(
            &instance,
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("the request is well formed"),
        )
        .await,
        send(&instance, login_request(USERNAME, PASSWORD)).await,
        send(&instance, login_request(USERNAME, "guessing")).await,
        send(
            &instance,
            Request::builder()
                .uri("/api/owner/session")
                .body(Body::empty())
                .expect("the request is well formed"),
        )
        .await,
        send(
            &instance,
            Request::builder()
                .uri("/nothing-is-here")
                .body(Body::empty())
                .expect("the request is well formed"),
        )
        .await,
    ];

    for response in responses {
        let status = response.status();
        let csp = response
            .headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .unwrap_or_else(|| panic!("a {status} response must carry a policy"))
            .to_str()
            .expect("the policy is ASCII")
            .to_string();

        assert!(csp.contains("'self'"), "{status}: {csp}");
        for remote in ["http:", "https:", "ws:", "wss:", "*"] {
            assert!(
                !csp.contains(remote),
                "{status}: the policy admits {remote}: {csp}"
            );
        }
    }
}

/// A writer that keeps every line tracing emits, so the test can read them.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Captured {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("the buffer is never poisoned").clone())
            .expect("tracing writes UTF-8")
    }
}

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the buffer is never poisoned")
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Captured {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Process-wide and installed before any request: a thread-scoped subscriber
/// misses events emitted on other threads.
fn captured() -> &'static Captured {
    static CAPTURED: OnceLock<Captured> = OnceLock::new();
    CAPTURED.get_or_init(|| {
        let captured = Captured::default();
        tracing::subscriber::set_global_default(
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::TRACE)
                .with_writer(captured.clone())
                .finish(),
        )
        .expect("no other subscriber is installed in this test binary");
        captured
    })
}

#[tokio::test]
async fn request_bodies_never_reach_the_log() {
    let instance = instance();

    assert_eq!(
        send(&instance, login_request(USERNAME, PASSWORD))
            .await
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        send(&instance, login_request(USERNAME, "another-secret-guess"))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );

    let log = captured().text();
    for secret in [PASSWORD, "another-secret-guess", USERNAME] {
        assert!(!log.contains(secret), "the log carries {secret}:\n{log}");
    }
}

#[test]
fn config_without_login_is_rejected() {
    let complete = config_text();
    assert!(Config::parse(&complete).is_ok());

    for missing in ["ownerUsername", "ownerPassword"] {
        let partial: String = complete
            .lines()
            .filter(|line| !line.starts_with(missing))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            Config::parse(&partial).is_err(),
            "a configuration without {missing} must be refused"
        );

        let blank = complete.replace(
            &complete
                .lines()
                .find(|line| line.starts_with(missing))
                .expect("the field is in the fixture")
                .to_string(),
            &format!("{missing} = \"\""),
        );
        assert!(
            Config::parse(&blank).is_err(),
            "a configuration with an empty {missing} must be refused"
        );
    }
}

#[test]
fn a_configuration_file_is_loaded_from_disk() {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let path = dir.path().join("eternia.toml");
    std::fs::write(&path, config_text()).expect("the fixture is written");

    let config = Config::load(&path).expect("a complete configuration loads");

    assert_eq!(config.owner_username, USERNAME);
    assert!(config.serves_https());
    assert!(Config::load(&dir.path().join("absent.toml")).is_err());
}

#[test]
fn the_owner_password_does_not_render_through_debug() {
    let config = Config::parse(&config_text()).expect("the fixture configuration is complete");

    let rendered = format!("{config:?}");

    assert!(!rendered.contains(PASSWORD), "{rendered}");
    assert!(
        rendered.contains(USERNAME),
        "the rest of the config is legible"
    );
}

/// The executable part of a snippet of Rust: comments — both `//` and
/// `/* */`, which may open and close mid-line — and the contents of string
/// literals removed, so a guard over it cannot be satisfied by a mention of
/// the construct it looks for inside prose or a message.
fn code_only(snippet: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = snippet.chars().collect();
    let mut i = 0;
    let mut in_string = false;
    let mut block_depth = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if block_depth > 0 {
            match (c, next) {
                ('/', Some('*')) => {
                    block_depth += 1;
                    i += 2;
                }
                ('*', Some('/')) => {
                    block_depth -= 1;
                    i += 2;
                }
                _ => i += 1,
            }
            continue;
        }
        if in_string {
            match c {
                '\\' => i += 2,
                '"' => {
                    in_string = false;
                    out.push('"');
                    i += 1;
                }
                _ => i += 1,
            }
            continue;
        }
        match (c, next) {
            ('/', Some('/')) => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                block_depth = 1;
                i += 2;
            }
            ('"', _) => {
                in_string = true;
                out.push('"');
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// Guards the shape of `credentials_match`, not its timing.
///
/// A timing measurement cannot be made stable here: the difference between an
/// early exit and a full comparison is tens of nanoseconds, below the noise of
/// the test environment. The behavioural property rests on `subtle` (ADR
/// 0004). The regression this catches is someone answering as soon as the
/// username fails to match, which turns the reply into a timing oracle that
/// status, headers and body cannot see.
#[test]
fn both_halves_are_always_compared() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/router.rs"))
        .expect("the source of the module under guard must be readable");

    let body = source
        .split("fn credentials_match(")
        .nth(1)
        .and_then(|rest| rest.split("\n}").next())
        .map(code_only)
        .expect("`credentials_match` must still be there to guard");

    assert_eq!(
        body.matches("ct_eq").count(),
        2,
        "both halves must be compared through `ct_eq`: {body}"
    );
    assert!(
        body.contains("user_ok & password_ok"),
        "the two results must be folded with the non-short-circuiting `&`: {body}"
    );
    for escape in ["return", "&&", "||", "if ", "?"] {
        assert!(
            !body.contains(escape),
            "`{escape}` can leave `credentials_match` before both halves are \
             compared: {body}"
        );
    }
    assert!(
        !body.contains("=="),
        "`credentials_match` must not decide with a short-circuiting `==`: {body}"
    );
}
