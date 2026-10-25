//! Running the pipeline and accepting a check-in, under a pinned clock and a
//! provider that records instead of sending (ADR 0016).
//!
//! The property worth most here is the one in `get_on_check_in_link_does_not_
//! check_in`: a mail gateway that opens every link in a message must not be
//! able to keep the switch alive on an owner who is no longer there.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_server::check_in::{check_in_url, CheckInToken, ProviderSet, Switch};
use eternia_server::config::Config;
use eternia_server::pipeline::{Delivery, Message, PipelineConfig};
use eternia_server::router::Instance;
use eternia_server::schedule::Event;
use eternia_server::throttle::{Clock, PinnedClock};
use eternia_server::{router, COOKIE_NAME};
use http_body_util::BodyExt;
use tower::ServiceExt;

const USERNAME: &str = "owner";
const PASSWORD: &str = "a-password-only-the-owner-knows";
const BASE_URL: &str = "https://eternia.example";
const DAY: u64 = 86_400;

fn days(n: u64) -> Duration {
    Duration::from_secs(n * DAY)
}

/// Two steps: a 5-day mail with a 10-day grace, then a 2-day SMS with a 6-day
/// grace.
fn config_text(data_directory: &std::path::Path) -> String {
    format!(
        r#"
ownerUsername = "{USERNAME}"
ownerPassword = "{PASSWORD}"
dataDirectory = "{}"
publicBaseUrl = "{BASE_URL}"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"

[[pipeline.notificationPipeline]]
order = 1
provider = "primary-mail"
frequency = "5d"
gracePeriod = "10d"
reminders = ["2d"]

[[pipeline.notificationPipeline]]
order = 2
provider = "backup-sms"
frequency = "2d"
gracePeriod = "6d"
"#,
        data_directory.display()
    )
}

fn config(data_directory: &std::path::Path) -> Config {
    Config::parse(&config_text(data_directory)).expect("the fixture configuration is complete")
}

fn pipeline(data_directory: &std::path::Path) -> PipelineConfig {
    config(data_directory)
        .pipeline
        .clone()
        .expect("the fixture declares a pipeline")
}

/// Accepts everything and keeps what it was handed, so a test can read the
/// link that went out.
#[derive(Default)]
struct Recorder {
    sent: Mutex<Vec<(String, Message)>>,
    answer: Mutex<Option<Delivery>>,
}

impl Recorder {
    fn sent(&self) -> Vec<(String, Message)> {
        self.sent.lock().expect("not poisoned").clone()
    }

    fn refusing() -> Self {
        Self {
            sent: Mutex::new(Vec::new()),
            answer: Mutex::new(Some(Delivery::Failed("no route".to_string()))),
        }
    }
}

impl ProviderSet for Recorder {
    fn send(&self, provider_id: &str, message: &Message) -> Delivery {
        self.sent
            .lock()
            .expect("not poisoned")
            .push((provider_id.to_string(), message.clone()));
        self.answer
            .lock()
            .expect("not poisoned")
            .clone()
            .unwrap_or(Delivery::Accepted)
    }
}

fn switch(directory: &std::path::Path, started: Duration) -> Switch {
    Switch::open(pipeline(directory), directory, started).expect("the switch state directory opens")
}

fn instance_with_switch(directory: &std::path::Path, clock: Arc<PinnedClock>) -> Arc<Instance> {
    Arc::new(
        Instance::with_clock(config(directory), clock)
            .with_switch()
            .expect("the switch state directory opens"),
    )
}

async fn send(instance: &Arc<Instance>, request: Request<Body>) -> Response {
    router(Arc::clone(instance))
        .oneshot(request)
        .await
        .expect("the router answers every request")
}

fn get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .expect("the request is well formed")
}

fn post(uri: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .body(Body::empty())
        .expect("the request is well formed")
}

async fn login(instance: &Arc<Instance>) -> String {
    let response = send(
        instance,
        Request::builder()
            .method("POST")
            .uri("/api/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(
                r#"{{"username":"{USERNAME}","password":"{PASSWORD}"}}"#
            )))
            .expect("the login request is well formed"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK, "the fixture logs in");
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .expect("a successful login sets a cookie")
        .to_str()
        .expect("the cookie is ASCII")
        .to_string();
    cookie
        .split(';')
        .next()
        .expect("the cookie has a name=value pair")
        .to_string()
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

/// A mail gateway or link scanner that opens every URL in a message must not
/// check the owner in: only the confirmation button's POST does (ADR 0016).
#[tokio::test]
async fn get_on_check_in_link_does_not_check_in() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let token = switch.token();
    let before = switch.state();

    clock.advance(days(3));
    let response = send(&instance, get(&format!("/api/check-in/{}", token.as_str()))).await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "a valid link is readable; it is acting on it that needs the button"
    );
    assert_eq!(
        switch.state(),
        before,
        "a GET left the cycle unchanged: same step, same instants, same token"
    );
    assert_eq!(
        switch.token(),
        token,
        "a GET did not retire the token, so the owner's own click still works"
    );

    let response = send(
        &instance,
        post(&format!("/api/check-in/{}", token.as_str())),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the POST the GET did not consume still checks in"
    );
    assert_ne!(
        switch.state(),
        before,
        "the POST is what moves the cycle, so the GET's inertness is not the endpoint being dead"
    );
}

/// The cycle restarts from the click (R1 in ADR 0016).
#[tokio::test]
async fn post_with_current_token_checks_in() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let token = switch.token();
    let recorder = Recorder::default();
    clock.advance(days(7));
    switch.tick(&recorder, BASE_URL, clock.now());
    assert!(
        switch.state().grace_since_epoch_secs.is_some(),
        "the fixture has the first step mid grace period before the check-in"
    );

    let checked_in_at = clock.now();
    let response = send(
        &instance,
        post(&format!("/api/check-in/{}", token.as_str())),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        body_of(response).await.contains("checked in"),
        "the owner is told the check-in landed"
    );

    let state = switch.state();
    assert_eq!(state.active_step, 0, "a check-in returns to the first step");
    assert_eq!(
        state.step_since_epoch_secs,
        checked_in_at.as_secs(),
        "the cycle restarts from the click, not from the grid"
    );
    assert_eq!(
        state.grace_since_epoch_secs, None,
        "no grace period is running after a check-in"
    );
    assert_eq!(state.last_attempt_epoch_secs, None);
    assert!(state.reminders_sent_secs.is_empty());
    assert!(!state.delivered_in_cycle);
    assert!(!state.activated);
}

/// A token is a capability and spends on use; a link kept from an earlier
/// cycle is no longer the owner speaking (ADR 0016).
#[tokio::test]
async fn used_or_superseded_token_is_rejected() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let first = switch.token();
    clock.advance(days(6));
    let response = send(
        &instance,
        post(&format!("/api/check-in/{}", first.as_str())),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the first use is accepted"
    );

    let second = switch.token();
    assert_ne!(second, first, "a check-in issues a fresh token");

    clock.advance(days(1));
    let after_first_use = switch.state();
    let response = send(
        &instance,
        post(&format!("/api/check-in/{}", first.as_str())),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::GONE,
        "a token already spent is refused"
    );
    assert_eq!(
        switch.state(),
        after_first_use,
        "the refused replay left the cycle untouched"
    );

    clock.advance(days(1));
    let response = send(
        &instance,
        post(&format!("/api/check-in/{}", second.as_str())),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let third = switch.token();

    clock.advance(days(1));
    let superseded = switch.state();
    let response = send(
        &instance,
        post(&format!("/api/check-in/{}", second.as_str())),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::GONE,
        "a token from an earlier cycle is refused"
    );
    assert_eq!(
        switch.state(),
        superseded,
        "the superseded token left the cycle untouched"
    );
    assert_eq!(switch.token(), third, "and did not rotate the live token");

    let response = send(&instance, get(&format!("/api/check-in/{}", first.as_str()))).await;
    assert_eq!(
        response.status(),
        StatusCode::GONE,
        "the page shown for a dead link says it is dead"
    );
}

/// ADR 0016 asks for at least 128 bits of randomness per token. Whoever holds
/// one can keep the switch alive, so a guessable token is a live owner.
#[tokio::test]
async fn check_in_token_has_at_least_128_bits() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let mut seen: Vec<CheckInToken> = Vec::new();
    let mut all_bytes: Vec<Vec<u8>> = Vec::new();
    for round in 0..8 {
        let token = switch.token();
        let text = token.as_str().to_string();

        let bytes = decode_hex(&text)
            .unwrap_or_else(|| panic!("round {round}: the token {text:?} is not hex"));
        assert!(
            bytes.len() >= 16,
            "round {round}: the token decodes to {} bytes, fewer than the 16 ADR 0016 requires",
            bytes.len()
        );
        assert!(
            !bytes.iter().all(|b| *b == bytes[0]),
            "round {round}: every byte of the token is the same, so it is not random"
        );
        assert!(
            !seen.contains(&token),
            "round {round}: the token repeats one already issued"
        );
        seen.push(token);
        all_bytes.push(bytes);

        clock.advance(days(1));
        let response = send(&instance, post(&format!("/api/check-in/{text}"))).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    // A counter, a timestamp or a seeded sequence would leave most byte
    // positions constant across the eight tokens; drawing from the CSPRNG
    // does not.
    let varying = (0..16)
        .filter(|i| all_bytes.iter().any(|bytes| bytes[*i] != all_bytes[0][*i]))
        .count();
    assert!(
        varying >= 14,
        "only {varying} of the first 16 byte positions differ across eight tokens, \
         which is not what independent draws look like"
    );
}

/// Downtime is resumed, not replayed: the instance picks up the step it was
/// on and does not send again what it already sent (ADR 0016).
#[tokio::test]
async fn schedule_state_survives_restart() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let started = days(100);

    let first = switch(directory.path(), started);
    let token = first.token();
    let recorder = Recorder::default();

    // Far enough for the first request and one re-send, and inside the first
    // step's grace period.
    let before_restart = started + days(11);
    let events = first.tick(&recorder, BASE_URL, before_restart);
    let sends_before = recorder.sent().len();
    assert!(
        sends_before >= 2,
        "the fixture sends more than once before the restart, so a replay would show"
    );
    assert_eq!(first.state().active_step, 0, "still on the first step");
    let state_before = first.state();
    drop(first);

    let resumed = switch(directory.path(), before_restart + days(1));
    assert_eq!(
        resumed.state(),
        state_before,
        "the restart resumed the stored state instead of starting a fresh cycle"
    );
    assert_eq!(
        resumed.token(),
        token,
        "the link already in the owner's inbox still works after a restart"
    );

    let replay = Recorder::default();
    let events_after = resumed.tick(&replay, BASE_URL, before_restart);
    assert!(
        events_after.is_empty(),
        "nothing was due again at the instant the restart resumed from, yet {events_after:?} fired"
    );
    assert!(
        replay.sent().is_empty(),
        "the restart resent {} message(s) that had already gone out",
        replay.sent().len()
    );

    // The stored instants are absolute, so a clock that went backwards over
    // the restart brings nothing forward.
    let rewound = switch(directory.path(), started);
    let backwards = Recorder::default();
    let events_backwards = rewound.tick(&backwards, BASE_URL, started);
    assert!(
        events_backwards.is_empty(),
        "a clock rewound to the instance's start replayed {events_backwards:?}"
    );
    assert!(
        !rewound.state().activated,
        "a clock rewound to the instance's start activated the switch"
    );

    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::SendRequest { .. })),
        "the fixture's first run did send a request"
    );
    let link = check_in_url(BASE_URL, &token);
    assert!(
        recorder
            .sent()
            .iter()
            .all(|(_, message)| message.body.contains(&link)),
        "every notice carries the cycle's check-in link"
    );
}

/// The dashboard check-in has no token, so the session is the only thing
/// standing between a passer-by and the switch.
#[tokio::test]
async fn dashboard_check_in_requires_session() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let recorder = Recorder::default();
    clock.advance(days(7));
    switch.tick(&recorder, BASE_URL, clock.now());
    let before = switch.state();
    assert!(
        before.grace_since_epoch_secs.is_some(),
        "the fixture is mid grace period, so a reset is visible"
    );

    let response = send(&instance, post("/api/owner/check-in")).await;
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "a request with no session is refused"
    );
    assert_eq!(
        switch.state(),
        before,
        "the refused request left the cycle unchanged"
    );

    let response = send(
        &instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/check-in")
            .header(header::COOKIE, format!("{COOKIE_NAME}=not-a-session"))
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "an invented session cookie is refused"
    );
    assert_eq!(switch.state(), before);

    let cookie = login(&instance).await;
    clock.advance(days(1));
    let checked_in_at = clock.now();
    let response = send(
        &instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/check-in")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the logged-in owner checks in without a token"
    );

    let after = switch.state();
    assert_eq!(after.active_step, 0);
    assert_eq!(after.grace_since_epoch_secs, None, "the cycle was reset");
    assert_eq!(after.step_since_epoch_secs, checked_in_at.as_secs());
    assert_ne!(
        after.token, before.token,
        "the dashboard check-in retires the link that was already in the owner's inbox"
    );
}

/// A provider's answer paces re-sends and decides nothing else: a step whose
/// provider refuses every message still hands over on its own schedule
/// (ADR 0016).
#[tokio::test]
async fn a_refusing_provider_does_not_move_the_schedule() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let started = days(100);
    let switch = switch(directory.path(), started);

    let refusing = Recorder::refusing();
    let events = switch.tick(&refusing, BASE_URL, started + days(60));

    assert!(
        !refusing.sent().is_empty(),
        "the refusing provider was asked to send"
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::HandOverUndelivered { from: 0, .. })),
        "the first step handed over as undelivered: {events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Activate { .. })),
        "a cycle nobody received does not activate: {events:?}"
    );
    assert!(
        !switch.state().delivered_in_cycle,
        "no send was recorded as accepted"
    );
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

include!("../../testing/code_only.rs");

/// Pins the *source* of a token's randomness, which the statistical check
/// above cannot.
///
/// That check tests diffusion, not entropy: any counter put through an
/// avalanche mix flips about half the output bits from one input bit, so
/// every byte position varies and the check passes while the token is
/// derived from the clock and computable by anyone who can guess the second
/// the cycle started. Only reading the draw itself tells the two apart. The
/// source is stripped of comments and string literals first, so a mention of
/// `fill_bytes` in prose cannot satisfy the guard.
#[test]
fn check_in_token_is_drawn_from_the_operating_system_csprng() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/check_in.rs"))
        .expect("the source of the module under guard must be readable");

    let body = source
        .split("fn generate(")
        .nth(1)
        .and_then(|rest| rest.split("\n    }").next())
        .map(code_only)
        .expect("`CheckInToken::generate` must still be there to guard");

    assert!(
        body.contains("rand::rng()"),
        "`CheckInToken::generate` must draw from `rand::rng()`, the operating \
         system's CSPRNG (ADR 0004): {body}"
    );
    assert!(
        body.contains("fill_bytes"),
        "`CheckInToken::generate` must fill the token with `fill_bytes`: {body}"
    );
    for derived in [
        "SystemTime",
        "now()",
        "elapsed",
        "wrapping_mul",
        "wrapping_add",
        "from_seed",
        "seed_from_u64",
        "AtomicU64",
        "AtomicUsize",
    ] {
        assert!(
            !body.contains(derived),
            "`CheckInToken::generate` must not derive the token from `{derived}`: \
             a token computable from the clock or a counter is guessable: {body}"
        );
    }
}

/// The `GET` must compare the offered token the way the `POST` does.
///
/// Both endpoints compare the same secret, so an early-exit `==` on the
/// inspect path reinstates on `GET` the character-at-a-time guess that
/// `ConstantTimeEq` closes on `POST`. The asymmetry is invisible to every
/// behavioural test — both spellings accept and refuse the same tokens — so
/// only reading the comparison catches it.
#[test]
fn the_inspect_endpoint_compares_the_token_in_constant_time() {
    let source = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/check_in_routes.rs"
    ))
    .expect("the source of the module under guard must be readable");

    let body = source
        .split("pub async fn inspect_check_in(")
        .nth(1)
        .and_then(|rest| rest.split("\n}").next())
        .map(code_only)
        .expect("`inspect_check_in` must still be there to guard");

    assert!(
        body.contains("matches("),
        "`inspect_check_in` must compare the token through `CheckInToken::matches`, \
         which folds in constant time: {body}"
    );
    assert!(
        !body.contains("=="),
        "`inspect_check_in` must not decide the match with `==`, which exits \
         at the first differing byte: {body}"
    );
}
