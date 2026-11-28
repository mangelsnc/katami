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
use eternia_server::check_in::{CheckInToken, ProviderSet, StoredState, Switch};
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

/// The API path a token is presented at.
fn check_in_path(token: &CheckInToken) -> String {
    format!("/api/check-in/{}", token_text(token))
}

/// The token's own characters, read the way the owner's mail client gets
/// them. Every exit of the type counts, so this moves the counter that
/// `the_check_in_path_reads_no_character_of_the_stored_token` measures, which
/// is why that test takes its baseline after its own calls.
fn token_text(token: &CheckInToken) -> String {
    token
        .link("")
        .into_string()
        .strip_prefix("/check-in/")
        .expect("a token's link is the check-in path followed by the token")
        .to_string()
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
    let response = send(&instance, get(&check_in_path(&token))).await;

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

    let response = send(&instance, post(&check_in_path(&token))).await;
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
    let response = send(&instance, post(&check_in_path(&token))).await;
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
    let response = send(&instance, post(&check_in_path(&first))).await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the first use is accepted"
    );

    let second = switch.token();
    assert_ne!(second, first, "a check-in issues a fresh token");

    clock.advance(days(1));
    let after_first_use = switch.state();
    let response = send(&instance, post(&check_in_path(&first))).await;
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
    let response = send(&instance, post(&check_in_path(&second))).await;
    assert_eq!(response.status(), StatusCode::OK);
    let third = switch.token();

    clock.advance(days(1));
    let superseded = switch.state();
    let response = send(&instance, post(&check_in_path(&second))).await;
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

    let response = send(&instance, get(&check_in_path(&first))).await;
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
        let text = token_text(&token);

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
    let link = token.link(BASE_URL).into_string();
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

/// The draw is measured over `DRAWS` tokens; the first `POSITION_DRAWS` of
/// them also feed the per-position count.
///
/// Measured on 2026-10-25 against the mutations below. The two clauses have
/// different reaches, and neither reaches "128 bits" on its own:
///
/// * The per-position count catches a *weak* stretch. A draw narrowed to one
///   byte and spread over the array with a shift-and-xor chain leaves byte
///   positions far short of `DISTINCT_VALUES_PER_POSITION`.
/// * It does **not** catch a strong one. A three-byte seed put through a
///   splitmix gives every position about 221 distinct values out of 512 —
///   the same as a real draw, because that is what a good mix is for — and
///   passed this clause when it was tried. What catches that seed is
///   distinctness over enough draws: 2^24 seeds collide about 128 times in
///   `DRAWS` tokens, where in 512 they collide 0.01 times.
const DRAWS: usize = 65_536;
const POSITION_DRAWS: usize = 512;
const DISTINCT_VALUES_PER_POSITION: usize = 150;

/// Measures the width of the draw from its output alone.
///
/// `check_in_token_has_at_least_128_bits` pins the length of the token and
/// that consecutive ones differ; neither says how much entropy went in. A
/// token seeded from one byte and stretched over thirty-two has 256 possible
/// values, exhaustible in under a second, while still being full length and
/// varying in every position.
///
/// What this adds is a lower bound on the seed, read from behaviour rather
/// than from source, so an evasion moved one function away is invisible to it
/// and still fails it. **It is a lower bound, not the 128-bit floor itself.**
/// Output alone cannot separate a true draw from a strong pseudorandom
/// function of a seed wide enough not to collide — that indistinguishability
/// is what such a function is for — and the draws needed to collide an n-byte
/// seed grow as 2^(4n), so eight bytes are already out of reach of any test
/// that runs. This reaches about four. ADR 0004 holds the rest: the bytes come
/// from an audited CSPRNG rather than from anything written here.
#[test]
fn check_in_token_is_drawn_at_full_width_from_the_operating_system_csprng() {
    let drawn: Vec<Vec<u8>> = (0..DRAWS)
        .map(|round| {
            let token = CheckInToken::generate();
            let text = token_text(&token);
            decode_hex(&text).unwrap_or_else(|| panic!("round {round}: {text:?} is not hex"))
        })
        .collect();

    let width = drawn[0].len();
    assert_eq!(width, 32, "the token is 32 bytes wide");
    assert!(
        drawn.iter().all(|bytes| bytes.len() == width),
        "the tokens are not all the same width, so the measurement below is not comparable"
    );

    let mut distinct_tokens = drawn.clone();
    distinct_tokens.sort_unstable();
    distinct_tokens.dedup();
    assert_eq!(
        distinct_tokens.len(),
        DRAWS,
        "only {} of {DRAWS} consecutive tokens are distinct. Two independent 32-byte draws \
         never collide in a run this short, so the token is a function of a seed small \
         enough to repeat: that seed, not the 32 bytes, is the entropy an attacker has to \
         search (ADR 0016)",
        distinct_tokens.len()
    );

    for position in 0..width {
        let mut values: Vec<u8> = drawn[..POSITION_DRAWS]
            .iter()
            .map(|bytes| bytes[position])
            .collect();
        values.sort_unstable();
        values.dedup();
        assert!(
            values.len() >= DISTINCT_VALUES_PER_POSITION,
            "byte {position} takes only {} distinct values across {POSITION_DRAWS} tokens, \
             fewer than the {DISTINCT_VALUES_PER_POSITION} an independent draw of 32 bytes \
             gives. The byte is near-constant, so whatever fills it is not the operating \
             system's CSPRNG (ADR 0004, ADR 0016)",
            values.len()
        );
    }
}

/// The check-in POST must not read a single character of the stored token:
/// the only comparison that does not is the constant-time fold.
///
/// This reads no source text. The characters sit behind a type whose field is
/// private to its own module, so every route to them outside that module goes
/// through a reader that increments a shared counter, and an accessor that
/// tries to reach the field without counting does not compile. A
/// variable-time `==` therefore moves the counter wherever it is written —
/// in the handler, in `check_in_with_token`, or in a helper in another
/// module — which is the indirection that defeated three source-text guards.
///
/// The accepted POST is measured as well as the rejected one: a guard that
/// only watched the rejection would miss a comparison on the success path.
/// Each exit of the type is then exercised on its own, so the counter is
/// proved live at every door rather than at one. A door added later needs no
/// inventory to catch it: reaching the characters at all means calling the
/// counting reader, and the alternative does not compile.
#[tokio::test]
async fn the_check_in_path_reads_no_character_of_the_stored_token() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let token = switch.token();
    let path = check_in_path(&token);

    // Taken after the test's own reads, so only what the request path does is
    // measured. The counter is shared by every clone of the stored token,
    // which is why this copy sees the server's reads.
    let baseline = token.characters_read();

    let wrong = format!("/api/check-in/{}", "0".repeat(64));
    let response = send(&instance, post(&wrong)).await;
    assert_eq!(
        response.status(),
        StatusCode::GONE,
        "the fixture's wrong token is rejected, so the rejection path really ran"
    );
    assert_eq!(
        token.characters_read(),
        baseline,
        "rejecting a check-in read the stored token's characters, which means the \
         comparison obtained them instead of folding them through \
         `CheckInToken::matches` in constant time"
    );

    let response = send(&instance, post(&path)).await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the fixture's valid token is accepted, so the acceptance path really ran"
    );
    assert_eq!(
        token.characters_read(),
        baseline,
        "accepting a check-in read the stored token's characters, which means the \
         comparison obtained them instead of folding them through \
         `CheckInToken::matches` in constant time"
    );

    // Every exit counts, and is shown to count here rather than assumed to.
    let before = token.characters_read();
    let _ = token.link(BASE_URL);
    assert_eq!(
        token.characters_read(),
        before + 1,
        "`CheckInToken::link` handed out the characters without moving the counter, so \
         the two assertions above would hold with the comparison written any way at all"
    );

    let before = token.characters_read();
    let _: String = token.clone().into();
    assert_eq!(
        token.characters_read(),
        before + 1,
        "`From<CheckInToken> for String` handed out the characters without moving the \
         counter, so it is a door the two assertions above do not watch"
    );

    let before = token.characters_read();
    let _ = serde_json::to_string(&token).expect("a token serialises as its characters");
    assert_eq!(
        token.characters_read(),
        before + 1,
        "serialising handed out the characters without moving the counter, so it is a \
         door the two assertions above do not watch"
    );
}

/// A pipeline whose every step carries a reminder, so a cycle driven to its
/// end leaves `reminders_sent` non-empty on the step that is still active.
/// The shared fixture's last step has no reminders, which would let that
/// field be its default at the instant the round trip is measured.
fn round_trip_config_text(data_directory: &std::path::Path) -> String {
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
reminders = ["1d"]
"#,
        data_directory.display()
    )
}

fn round_trip_switch(directory: &std::path::Path, started: Duration) -> Switch {
    let pipeline = Config::parse(&round_trip_config_text(directory))
        .expect("the round-trip fixture configuration is complete")
        .pipeline
        .clone()
        .expect("the round-trip fixture declares a pipeline");
    Switch::open(pipeline, directory, started).expect("the switch state directory opens")
}

/// Runs the switch the way the runner does — waking at each due instant
/// rather than resolving a whole span in one call — up to and including
/// `until`, and answers every send as accepted unless `run_until_with` is
/// given other providers.
///
/// The wake count is bounded because a switch that loses a field on every
/// persist can stop making progress: `next_due` keeps naming an instant that
/// `tick` no longer moves past, and an unbounded loop would hang instead of
/// failing. The bound is far above the fixture's dozen wakes, so reaching it
/// means the schedule stalled.
fn run_until(switch: &Switch, started: Duration, until: Duration) {
    run_until_with(switch, started, until, &Recorder::default());
}

fn run_until_with(
    switch: &Switch,
    started: Duration,
    until: Duration,
    providers: &dyn ProviderSet,
) {
    const MAX_WAKES: usize = 1_000;

    let mut now = started;
    for wake in 0..=MAX_WAKES {
        assert!(
            wake < MAX_WAKES,
            "the schedule made no progress: {MAX_WAKES} wakes between day {} and day {} without \
             reaching the end, which means a tick stopped advancing the state it persists",
            started.as_secs() / DAY,
            until.as_secs() / DAY
        );
        let Some(delta) = switch.next_due(now) else {
            break;
        };
        let due = now + delta;
        if due > until {
            break;
        }
        now = due;
        switch.tick(providers, BASE_URL, now);
    }
}

/// Refuses every send through one provider and accepts the rest.
struct RefusingOnly(&'static str);

impl ProviderSet for RefusingOnly {
    fn send(&self, provider_id: &str, _message: &Message) -> Delivery {
        if provider_id == self.0 {
            Delivery::Failed("no route".to_string())
        } else {
            Delivery::Accepted
        }
    }
}

const STARTED: Duration = Duration::from_secs(100 * DAY);
/// The fixture's first step hands over on day 115 and the second runs out on
/// day 121, which opens the final grace; the default final grace is seven
/// days, so activation is due on day 128.
const FINAL_GRACE_BEGINS: Duration = Duration::from_secs(121 * DAY);
const AFTER_ACTIVATION: Duration = Duration::from_secs(128 * DAY);

/// Every field of `StoredState` crosses a restart, not only the ones some
/// other test happens to read.
///
/// The expected value is a struct literal naming all eleven fields, and it must
/// stay that way: **do not replace the named fields with a `..` rest
/// pattern**, and do not compare field by field. A field added to
/// `StoredState` then fails this test crate's build with E0063 until it is
/// carried through the round trip deliberately, which is the only thing that
/// stops the next field from crossing the restart boundary unproved.
#[tokio::test]
async fn the_stored_state_survives_a_reopen_whole() {
    let directory = tempfile::tempdir().expect("a temporary data directory");

    // A check-in at the start leaves the timeline as it was and gives the
    // last check-in an instant; the refused first step leaves its provider
    // recorded as undelivered while the second step still reaches the owner.
    let first = round_trip_switch(directory.path(), STARTED);
    first
        .check_in_as_owner(STARTED)
        .expect("the fixture's check-in is stored");
    run_until_with(
        &first,
        STARTED,
        AFTER_ACTIVATION,
        &RefusingOnly("primary-mail"),
    );
    let before = first.state();

    // Each field differs from the value a fresh cycle would hold, so a field
    // lost on the way to disk or back changes the comparison below.
    let untouched = tempfile::tempdir().expect("a second temporary data directory");
    let fresh = round_trip_switch(untouched.path(), STARTED).state();
    assert_ne!(
        before.active_step, fresh.active_step,
        "the driven state must differ from a fresh one in active_step"
    );
    assert_ne!(
        before.step_since_epoch_secs, fresh.step_since_epoch_secs,
        "the driven state must differ from a fresh one in step_since"
    );
    assert_ne!(
        before.grace_since_epoch_secs, fresh.grace_since_epoch_secs,
        "the driven state must differ from a fresh one in grace_since"
    );
    assert_ne!(
        before.last_attempt_epoch_secs, fresh.last_attempt_epoch_secs,
        "the driven state must differ from a fresh one in last_attempt"
    );
    assert_ne!(
        before.reminders_sent_secs, fresh.reminders_sent_secs,
        "the driven state must differ from a fresh one in reminders_sent"
    );
    assert_ne!(
        before.delivered_in_cycle, fresh.delivered_in_cycle,
        "the driven state must differ from a fresh one in delivered_in_cycle"
    );
    assert_ne!(
        before.final_grace_since_epoch_secs, fresh.final_grace_since_epoch_secs,
        "the driven state must differ from a fresh one in final_grace_since"
    );
    assert_ne!(
        before.activated, fresh.activated,
        "the driven state must differ from a fresh one in activated"
    );
    assert_ne!(
        before.last_check_in_epoch_secs, fresh.last_check_in_epoch_secs,
        "the driven state must differ from a fresh one in last_check_in"
    );
    assert_ne!(
        before.undelivered_providers, fresh.undelivered_providers,
        "the driven state must differ from a fresh one in undelivered_providers"
    );
    assert_ne!(
        before.token, fresh.token,
        "two switches must not share a token"
    );

    drop(first);
    let resumed = round_trip_switch(directory.path(), AFTER_ACTIVATION + days(1));

    assert_eq!(
        resumed.state(),
        StoredState {
            active_step: 1,
            step_since_epoch_secs: 115 * DAY,
            grace_since_epoch_secs: Some(115 * DAY),
            last_attempt_epoch_secs: Some(121 * DAY),
            reminders_sent_secs: vec![DAY],
            delivered_in_cycle: true,
            final_grace_since_epoch_secs: Some(121 * DAY),
            activated: true,
            last_check_in_epoch_secs: Some(100 * DAY),
            undelivered_providers: vec!["primary-mail".to_string()],
            token: before.token.clone(),
        },
        "a field of the switch's state did not survive the reopen"
    );
}

/// The final grace is the last margin the owner has, and it is counted from
/// the instant it began. An instance that forgets that instant on a restart
/// restarts the margin, so a switch belonging to an owner who has genuinely
/// died may never fire — and nothing fails while that happens.
#[tokio::test]
async fn a_running_final_grace_keeps_its_instant_across_a_reopen() {
    let directory = tempfile::tempdir().expect("a temporary data directory");

    let first = round_trip_switch(directory.path(), STARTED);
    run_until(&first, STARTED, FINAL_GRACE_BEGINS);
    let state = first.state();
    assert_eq!(
        state.final_grace_since_epoch_secs,
        Some(121 * DAY),
        "the fixture reached the final grace, so there is an instant to lose"
    );
    assert!(
        !state.activated,
        "the final grace is still running, not already spent"
    );
    drop(first);

    let resumed = round_trip_switch(directory.path(), FINAL_GRACE_BEGINS + days(1));
    assert_eq!(
        resumed.state().final_grace_since_epoch_secs,
        Some(121 * DAY),
        "the reopen lost the instant the final grace began, so the margin restarts \
         on every restart and activation is postponed indefinitely"
    );

    // Pinned to the instant rather than to being merely `Some`: activation is
    // due one final grace period after day 121 and at no later day.
    let recorder = Recorder::default();
    let events = resumed.tick(&recorder, BASE_URL, Duration::from_secs(128 * DAY));
    assert!(
        events.iter().any(
            |event| matches!(event, Event::Activate { at } if *at == Duration::from_secs(128 * DAY))
        ),
        "activation was not due on day 128 after the reopen: {events:?}"
    );
}

/// Reminders already sent are not sent again after a restart. A dead man's
/// switch that re-sends its notices on every reboot teaches the owner to
/// ignore exactly the messages activation depends on them reading.
#[tokio::test]
async fn reminders_already_sent_are_not_re_sent_after_a_reopen() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let reminder_sent = Duration::from_secs(113 * DAY);

    let first = round_trip_switch(directory.path(), STARTED);
    run_until(&first, STARTED, reminder_sent);
    assert_eq!(
        first.state().reminders_sent_secs,
        vec![2 * DAY],
        "the fixture sent the first step's reminder, so there is one to re-send"
    );
    drop(first);

    let resumed = round_trip_switch(directory.path(), reminder_sent);
    assert_eq!(
        resumed.state().reminders_sent_secs,
        vec![2 * DAY],
        "the reopen forgot which reminders had gone out"
    );

    let replay = Recorder::default();
    let events = resumed.tick(&replay, BASE_URL, reminder_sent);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::SendReminder { .. })),
        "a reminder already sent fired again after the reopen: {events:?}"
    );
    assert!(
        replay.sent().is_empty(),
        "the reopen re-sent {} message(s) that had already gone out",
        replay.sent().len()
    );
}

fn get_with_cookie(uri: &str, cookie: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .expect("the request is well formed")
}

async fn switch_state(instance: &Arc<Instance>, cookie: &str) -> serde_json::Value {
    let response = send(instance, get_with_cookie("/api/owner/switch", cookie)).await;
    assert_eq!(
        response.status(),
        StatusCode::OK,
        "the logged-in owner reads the switch's state"
    );
    serde_json::from_str(&body_of(response).await).expect("the switch's state is JSON")
}

/// A broken provider does not activate anything, so the dashboard is the only
/// place the owner learns of it (ADR 0016 'Semantics', ADR 0023 section 4).
#[tokio::test]
async fn state_reports_undelivered_step() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");
    let cookie = login(&instance).await;
    let refusing = Recorder::refusing();

    // The first step first tries on day 105 and hands over one grace period
    // later, on day 115.
    clock.advance(days(14));
    switch.tick(&refusing, BASE_URL, clock.now());
    assert!(
        !refusing.sent().is_empty(),
        "the fixture's provider was asked and refused before the grace period ran out"
    );
    let state = switch_state(&instance, &cookie).await;
    assert_eq!(
        state["undelivered"], false,
        "a failure inside the grace period is not yet an undelivered step: {state}"
    );

    clock.advance(days(1));
    switch.tick(&refusing, BASE_URL, clock.now());
    let state = switch_state(&instance, &cookie).await;
    assert_eq!(
        state["undelivered"], true,
        "the first step ran a full grace period with no send accepted: {state}"
    );
    assert_eq!(
        state["undeliveredProviders"],
        serde_json::json!(["primary-mail"]),
        "the warning names the provider that failed: {state}"
    );
    assert_eq!(state["activeStep"]["order"], 2, "the second step took over");
    assert_eq!(state["activated"], false);

    let reopened = instance_with_switch(directory.path(), Arc::clone(&clock));
    let reopened_cookie = login(&reopened).await;
    assert_eq!(
        switch_state(&reopened, &reopened_cookie).await["undelivered"],
        true,
        "the failure survives a restart"
    );

    let response = send(
        &instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/check-in")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        switch_state(&instance, &cookie).await["undelivered"],
        true,
        "a check-in proves the owner is there, not that the provider works"
    );

    // The check-in on day 115 makes the first step's request due on day 120.
    clock.advance(days(5));
    switch.tick(&Recorder::default(), BASE_URL, clock.now());
    assert_eq!(
        switch_state(&instance, &cookie).await["undelivered"],
        false,
        "a send through the provider that failed was accepted, so it works again"
    );
}

/// Whoever is not logged in learns nothing of the owner's schedule: when the
/// next notice goes out says when the owner is expected to answer.
#[tokio::test]
async fn switch_state_requires_session() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));

    let cookie = login(&instance).await;
    let allowed = send(&instance, get_with_cookie("/api/owner/switch", &cookie)).await;
    assert_eq!(
        allowed.status(),
        StatusCode::OK,
        "the endpoint exists, so the refusals below are refusals and not a missing route"
    );
    let facts = body_of(allowed).await;
    assert!(
        facts.contains("nextSend"),
        "the owner's answer has the facts: {facts}"
    );

    for (what, request) in [
        ("no session", get("/api/owner/switch")),
        (
            "an invented session cookie",
            get_with_cookie("/api/owner/switch", &format!("{COOKIE_NAME}=not-a-session")),
        ),
    ] {
        let response = send(&instance, request).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "a request with {what} is refused"
        );
        let body = body_of(response).await;
        for fact in [
            "lastCheckIn",
            "activeStep",
            "nextSend",
            "undelivered",
            "activated",
            "primary-mail",
            &(105 * DAY).to_string(),
        ] {
            assert!(
                !body.contains(fact),
                "the refusal for {what} carries {fact:?}: {body}"
            );
        }
    }
}

#[tokio::test]
async fn state_reports_last_check_in_next_send_and_activation() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");
    let cookie = login(&instance).await;

    let state = switch_state(&instance, &cookie).await;
    assert_eq!(
        state["lastCheckIn"],
        serde_json::Value::Null,
        "no check-in has happened yet: {state}"
    );

    clock.advance(days(3));
    let response = send(
        &instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/check-in")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let state = switch_state(&instance, &cookie).await;
    assert_eq!(state["lastCheckIn"], 103 * DAY, "{state}");
    assert_eq!(
        state["nextSend"],
        108 * DAY,
        "the first step's request goes out one frequency after the check-in: {state}"
    );
    assert_eq!(state["activeStep"]["order"], 1);
    assert_eq!(state["activeStep"]["channel"], "mail");
    assert_eq!(state["activated"], false, "{state}");
    assert_eq!(state["finalGraceEndsAt"], serde_json::Value::Null);

    // Every send accepted: the request of day 108 starts a ten-day grace, the
    // second step takes over on day 118 and runs out six days later, which
    // opens the final grace on day 124; seven days after that it activates.
    run_until(switch, days(103), days(124));
    let state = switch_state(&instance, &cookie).await;
    assert_eq!(state["activated"], false, "{state}");
    assert_eq!(state["finalGraceEndsAt"], 131 * DAY, "{state}");

    run_until(switch, days(124), days(131));
    let state = switch_state(&instance, &cookie).await;
    assert_eq!(state["activated"], true, "{state}");
    assert_eq!(
        state["lastCheckIn"],
        103 * DAY,
        "activation does not rewrite the last check-in: {state}"
    );
    assert_eq!(
        state["nextSend"],
        serde_json::Value::Null,
        "nothing more is sent to the owner after activation: {state}"
    );
}

/// A state file written before the switch recorded its last check-in and its
/// undelivered providers still resumes its cycle instead of starting a fresh
/// one, which would postpone activation by a whole cycle on an upgrade.
#[tokio::test]
async fn a_state_file_without_the_later_fields_still_resumes() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let token = serde_json::to_string(&CheckInToken::generate()).expect("a token serialises");
    let switch_directory = directory.path().join("switch");
    std::fs::create_dir_all(&switch_directory).expect("the switch directory is created");
    std::fs::write(
        switch_directory.join("state.json"),
        format!(
            r#"{{
  "activeStep": 1,
  "stepSinceEpochSecs": {step_since},
  "graceSinceEpochSecs": null,
  "lastAttemptEpochSecs": {step_since},
  "remindersSentSecs": [],
  "deliveredInCycle": true,
  "finalGraceSinceEpochSecs": null,
  "activated": false,
  "token": {token}
}}"#,
            step_since = 115 * DAY
        ),
    )
    .expect("the older state file is written");

    let resumed = switch(directory.path(), days(116));
    let state = resumed.state();
    assert_eq!(state.active_step, 1, "the stored cycle resumed: {state:?}");
    assert_eq!(state.step_since_epoch_secs, 115 * DAY);
    assert_eq!(state.last_check_in_epoch_secs, None);
    assert!(state.undelivered_providers.is_empty());
}

/// The instant at which a test's clock is pinned, so the date the answer
/// carries can be written out in full rather than recomputed from the
/// configuration the handler also reads.
fn at(epoch_seconds: u64) -> Duration {
    Duration::from_secs(epoch_seconds)
}

/// The value of `next_request_at` in a body, or `None` if the body has no
/// such field.
fn next_request_at(body: &str) -> Option<String> {
    let parsed: serde_json::Value =
        serde_json::from_str(body).expect("every answer of these endpoints is JSON");
    parsed.get("next_request_at").map(|value| {
        value
            .as_str()
            .expect("next_request_at is a string when present")
            .to_string()
    })
}

/// A confirmed check-in tells the owner when the next request goes out, so
/// the page can say there is nothing more to do until then.
///
/// The clock is pinned to 2026-02-26T23:59:01Z and the fixture's first step
/// has a 5-day frequency, so the answer is 2026-03-03T23:59:01Z: five days
/// across a month boundary. The expected instant is written out rather than
/// derived from the configuration, so no change that moves both the schedule
/// and the fixture can keep this test passing.
#[tokio::test]
async fn token_check_in_reports_when_the_next_request_goes_out() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(at(1_772_150_341));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let response = send(&instance, post(&check_in_path(&switch.token()))).await;
    assert_eq!(response.status(), StatusCode::OK);

    let body = body_of(response).await;
    assert_eq!(
        next_request_at(&body).as_deref(),
        Some("2026-03-03T23:59:01Z"),
        "the confirmation carries the instant of the next request: {body}"
    );
}

/// The dashboard check-in answers the same field as the token one: the owner
/// learns the same thing whichever button they pressed.
///
/// Pinned to 2026-11-27T16:24:36Z, so the first step's 5-day frequency puts
/// the next request at 2026-12-02T16:24:36Z.
#[tokio::test]
async fn owner_check_in_reports_when_the_next_request_goes_out() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(at(1_795_796_676));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));

    let cookie = login(&instance).await;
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
    assert_eq!(response.status(), StatusCode::OK);

    let body = body_of(response).await;
    assert_eq!(
        next_request_at(&body).as_deref(),
        Some("2026-12-02T16:24:36Z"),
        "the dashboard check-in carries the same field: {body}"
    );
}

/// A check-in during the final grace period of ADR 0023 cancels it: what the
/// owner is told is when the fresh cycle asks again, never the instant the
/// grace would have run out at.
///
/// The check-in is pinned to 2026-12-29T07:05:09Z, so the fresh cycle's first
/// request is 2027-01-03T07:05:09Z, across the end of the year.
#[tokio::test]
async fn a_check_in_during_the_final_grace_reports_the_fresh_cycle() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(at(1_798_527_909 - 24 * DAY));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let started = clock.now();
    clock.advance(days(24));
    run_until(switch, started, clock.now());
    let grace_since = switch
        .state()
        .final_grace_since_epoch_secs
        .expect("the fixture exhausted every step and entered the final grace period");
    let grace_ends_at = grace_since + 7 * DAY;
    assert!(
        grace_ends_at > clock.now().as_secs(),
        "the final grace period is still running at the check-in"
    );

    assert_eq!(
        clock.now(),
        at(1_798_527_909),
        "the check-in happens at the instant the expected date is written for"
    );
    let response = send(&instance, post(&check_in_path(&switch.token()))).await;
    assert_eq!(response.status(), StatusCode::OK);

    let body = body_of(response).await;
    assert_eq!(
        next_request_at(&body).as_deref(),
        Some("2027-01-03T07:05:09Z"),
        "the answer is the fresh cycle's first request: {body}"
    );
    assert_ne!(
        next_request_at(&body).as_deref(),
        Some(eternia_server::timestamp::rfc3339_utc(at(grace_ends_at)).as_str()),
        "the answer is not the instant the abandoned grace period would have ended at"
    );
    assert_eq!(
        switch.state().final_grace_since_epoch_secs,
        None,
        "the check-in cancelled the final grace period"
    );
}

/// A refusal carries no date. A spent link and a request with no session both
/// tell their holder only that they cannot act, never where the cycle stands.
#[tokio::test]
async fn a_refused_check_in_reports_no_date() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(at(1_772_150_341));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let token = switch.token();
    let accepted = send(&instance, post(&check_in_path(&token))).await;
    assert_eq!(accepted.status(), StatusCode::OK);
    assert!(
        next_request_at(&body_of(accepted).await).is_some(),
        "the accepted check-in did carry a date, so its absence below is the refusal"
    );

    let spent = send(&instance, post(&check_in_path(&token))).await;
    assert_eq!(spent.status(), StatusCode::GONE);
    let body = body_of(spent).await;
    assert_eq!(
        next_request_at(&body),
        None,
        "a spent link is told nothing about the cycle: {body}"
    );

    let unauthorised = send(&instance, post("/api/owner/check-in")).await;
    assert_eq!(unauthorised.status(), StatusCode::UNAUTHORIZED);
    let body = body_of(unauthorised).await;
    assert_eq!(
        next_request_at(&body),
        None,
        "a request with no session is told nothing about the cycle: {body}"
    );
}

/// Reading a link discloses nothing about the cycle. Whoever holds the URL —
/// including a mail gateway that opened it on its own — learns only whether
/// the link is still usable, so the body carries the message and nothing
/// else.
#[tokio::test]
async fn reading_a_check_in_link_discloses_no_date() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(at(1_772_150_341));
    let instance = instance_with_switch(directory.path(), Arc::clone(&clock));
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let token = switch.token();
    let response = send(&instance, get(&check_in_path(&token))).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    let parsed: serde_json::Value =
        serde_json::from_str(&body).expect("the answer to a GET is JSON");
    let fields: Vec<&String> = parsed
        .as_object()
        .expect("the answer is an object")
        .keys()
        .collect();
    assert_eq!(
        fields,
        vec!["message"],
        "the readable answer carries the message and no other field: {body}"
    );

    // Any of the shapes a date could take: the rendered instant, the calendar
    // day alone, and the epoch seconds the instance stores.
    let now = clock.now();
    for forbidden in [
        eternia_server::timestamp::rfc3339_utc(now),
        eternia_server::timestamp::rfc3339_utc(now + days(5)),
        eternia_server::timestamp::iso8601_day(now),
        eternia_server::timestamp::iso8601_day(now + days(5)),
        now.as_secs().to_string(),
        (now + days(5)).as_secs().to_string(),
    ] {
        assert!(
            !body.contains(&forbidden),
            "the body discloses {forbidden}: {body}"
        );
    }

    let after = send(&instance, get(&check_in_path(&token))).await;
    assert_eq!(
        after.status(),
        StatusCode::OK,
        "the link is still readable, so the checks above ran against a live answer"
    );
}
