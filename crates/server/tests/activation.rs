//! The moment the dead man's switch fires: the heirs are told and the unlock
//! addresses open (ADR 0015, ADR 0016).
//!
//! Two failures matter here and they point opposite ways. Opening an unlock
//! address a moment too early tells a scanner that a vault exists and that
//! its owner has stopped answering; never opening it means nobody is ever
//! told. Both are pinned against literals rather than against values these
//! tests also compute, because a guard that compares the code to itself
//! survives the code degenerating.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_server::activation::{self, Notified, Outcome};
use eternia_server::check_in::{ProviderSet, Switch};
use eternia_server::config::{Config, Language};
use eternia_server::pipeline::{Delivery, Message, PipelineConfig};
use eternia_server::router;
use eternia_server::router::Instance;
use eternia_server::schedule::Event;
use eternia_server::throttle::{Clock, PinnedClock};
use eternia_store::{Heir, NewVaultRequest, Store};
use http_body_util::BodyExt;
use tower::ServiceExt;

const USERNAME: &str = "owner";
const PASSWORD: &str = "a-password-only-the-owner-knows";
const BASE_URL: &str = "https://eternia.example";
const DAY: u64 = 86_400;

/// The exact bytes a closed unlock address answers with. Written out here
/// rather than imported, so that changing the server's constant fails this
/// file instead of moving with it.
const CLOSED_BODY: &str = r#"{"message":"not found"}"#;

/// One mail provider, then a second: the order the fall-through follows.
/// A 5-day mail step with a 10-day grace, so activation is reachable in one
/// hand-over-free cycle, and an SMS step behind it because a pipeline needs
/// two channel types to validate (ADR 0023).
fn config_text(data_directory: &std::path::Path, language: &str) -> String {
    format!(
        r#"
ownerUsername = "{USERNAME}"
ownerPassword = "{PASSWORD}"
dataDirectory = "{}"
publicBaseUrl = "{BASE_URL}"
language = "{language}"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.mailProviders]]
id = "backup-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"

[[pipeline.notificationPipeline]]
order = 1
provider = "primary-mail"
frequency = "5d"
gracePeriod = "10d"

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
    Config::parse(&config_text(data_directory, "en"))
        .expect("the fixture configuration is complete")
}

fn pipeline(data_directory: &std::path::Path) -> PipelineConfig {
    config(data_directory)
        .pipeline
        .clone()
        .expect("the fixture declares a pipeline")
}

fn days(n: u64) -> Duration {
    Duration::from_secs(n * DAY)
}

/// Accepts from the providers named in `accepting` and refuses from every
/// other, recording what it was handed either way.
struct Providers {
    sent: Mutex<Vec<(String, Message)>>,
    accepting: BTreeSet<String>,
}

impl Providers {
    fn accepting_all() -> Self {
        Self {
            sent: Mutex::new(Vec::new()),
            accepting: ["primary-mail", "backup-mail", "backup-sms"]
                .into_iter()
                .map(String::from)
                .collect(),
        }
    }

    fn accepting_only(id: &str) -> Self {
        Self {
            sent: Mutex::new(Vec::new()),
            accepting: [id.to_string()].into_iter().collect(),
        }
    }

    fn sent(&self) -> Vec<(String, Message)> {
        self.sent.lock().expect("not poisoned").clone()
    }
}

impl ProviderSet for Providers {
    fn send(&self, provider_id: &str, message: &Message) -> Delivery {
        self.sent
            .lock()
            .expect("not poisoned")
            .push((provider_id.to_string(), message.clone()));
        if self.accepting.contains(provider_id) {
            Delivery::Accepted
        } else {
            Delivery::Failed("this provider is down in the fixture".to_string())
        }
    }
}

fn instance(directory: &std::path::Path, clock: Arc<PinnedClock>) -> Arc<Instance> {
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
    response
        .headers()
        .get(header::SET_COOKIE)
        .expect("a successful login sets a cookie")
        .to_str()
        .expect("the cookie is ASCII")
        .split(';')
        .next()
        .expect("the cookie has a name=value pair")
        .to_string()
}

/// A response flattened to the bytes a caller can observe: the status, every
/// header in a fixed order, and the body.
async fn observable(response: Response) -> (u16, Vec<(String, String)>, String) {
    let status = response.status().as_u16();
    let mut headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                String::from_utf8_lossy(value.as_bytes()).to_string(),
            )
        })
        .collect();
    headers.sort();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("the body is readable")
        .to_bytes();
    (
        status,
        headers,
        String::from_utf8(bytes.to_vec()).expect("the body is UTF-8"),
    )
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

/// Everything the one-time creation response hands the owner, kept so the
/// notices can be checked against the real secrets rather than against
/// placeholders.
struct Created {
    vault_id: String,
    vault_name: String,
    heirs: Vec<(String, String)>,
    password: String,
    destruction_key: String,
    shares: Vec<String>,
}

/// Creates a vault through the owner's own endpoint, so what the test holds
/// is exactly what the owner was shown once.
async fn create_vault(instance: &Arc<Instance>, cookie: &str, name: &str) -> Created {
    let heirs = [
        ("Ada Lovelace", "ada@example.org"),
        ("Grace Hopper", "grace@example.org"),
    ];
    let body = format!(
        r#"{{"name":"{name}","threshold":2,"heirs":[{}]}}"#,
        heirs
            .iter()
            .map(|(n, e)| format!(r#"{{"name":"{n}","email":"{e}","phone":"+34600000000"}}"#))
            .collect::<Vec<_>>()
            .join(",")
    );
    let response = send(
        instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/vaults")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .body(Body::from(body))
            .expect("the creation request is well formed"),
    )
    .await;
    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "the fixture creates its vault"
    );
    let parsed: serde_json::Value =
        serde_json::from_str(&body_of(response).await).expect("the creation answers JSON");
    Created {
        vault_id: parsed["vault"]["id"]
            .as_str()
            .expect("a created vault has an id")
            .to_string(),
        vault_name: name.to_string(),
        heirs: heirs
            .iter()
            .map(|(n, e)| (n.to_string(), e.to_string()))
            .collect(),
        password: parsed["password"]
            .as_str()
            .expect("the creation returns the vault password")
            .to_string(),
        destruction_key: parsed["destruction_key"]
            .as_str()
            .expect("the creation returns the destruction key")
            .to_string(),
        shares: parsed["shares"]
            .as_array()
            .expect("the creation returns the shares")
            .iter()
            .map(|s| s["share"].as_str().expect("each share is text").to_string())
            .collect(),
    }
}

/// Runs the pipeline forward until it activates, through providers that all
/// accept, and returns what went to the owner on the way.
fn activate(switch: &Switch, clock: &PinnedClock, providers: &Providers) {
    let mut activated = false;
    for _ in 0..64 {
        clock.advance(days(1));
        for event in switch.tick(providers, BASE_URL, clock.now()) {
            if matches!(event, Event::Activate { .. }) {
                activated = true;
            }
        }
        if activated {
            break;
        }
    }
    assert!(
        activated,
        "the fixture's single 5-day step with a 10-day grace activates within 64 days"
    );
    assert!(
        switch.state().activated,
        "and the switch records it, which is what the unlock address reads"
    );
}

/// An unlock address a real vault owns and one no vault owns must be
/// indistinguishable before activation: status, headers and body.
///
/// Anchored on literals rather than on the two responses merely agreeing,
/// because two responses that both degenerated would also agree. 404 and
/// `CLOSED_BODY` are what the fallback already answers for a path that
/// matches nothing, and an attacker enumerating ids learns nothing from it.
#[tokio::test]
async fn unlock_address_hidden_until_activation() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;

    let unknown = "0123456789abcdef0123456789abcdef";
    assert_ne!(
        vault.vault_id, unknown,
        "the unknown id the comparison uses is not the vault's"
    );
    assert!(
        Store::open(directory.path())
            .expect("the data directory opens")
            .record(&vault.vault_id)
            .is_ok(),
        "the vault really is on disk, so the hidden answer is the gate and not an absent vault"
    );

    let real =
        observable(send(&instance, get(&format!("/api/unlock/{}", vault.vault_id))).await).await;
    let absent = observable(send(&instance, get(&format!("/api/unlock/{unknown}"))).await).await;

    assert_eq!(
        real.0, 404,
        "a real vault's address answers 404 while the switch has not fired"
    );
    assert_eq!(real.2, CLOSED_BODY, "and with exactly the closed body");
    assert_eq!(
        absent.0, 404,
        "an id no vault has answers 404, which is the answer being borrowed"
    );
    assert_eq!(absent.2, CLOSED_BODY);
    assert_eq!(
        real, absent,
        "every observable byte agrees: status, headers and body"
    );
    assert!(
        !real.2.contains(&vault.vault_id) && !real.2.contains(&vault.vault_name),
        "and the closed answer names neither the id asked for nor the vault behind it"
    );
}

/// After activation the page is told how many inputs to draw, and k is not in
/// the answer (ADR 0015).
#[tokio::test]
async fn unlock_address_opens_after_activation() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let before = send(&instance, get(&format!("/api/unlock/{}", vault.vault_id))).await;
    assert_eq!(
        before.status(),
        StatusCode::NOT_FOUND,
        "the address is closed before the fixture activates, so what follows is the change"
    );

    activate(switch, &clock, &Providers::accepting_all());

    let response = send(&instance, get(&format!("/api/unlock/{}", vault.vault_id))).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_of(response).await;
    let parsed: serde_json::Value = serde_json::from_str(&body).expect("the answer is JSON");
    assert_eq!(
        parsed["total"].as_u64(),
        Some(2),
        "the page is told to draw one input per heir, and the fixture has two"
    );
    assert!(
        parsed.get("threshold").is_none(),
        "k is not in the answer: ADR 0015 does not display it"
    );

    let unknown = send(
        &instance,
        get("/api/unlock/0123456789abcdef0123456789abcdef"),
    )
    .await;
    assert_eq!(
        unknown.status(),
        StatusCode::NOT_FOUND,
        "activation opens the vaults that exist, not every address"
    );
}

/// Every heir of every vault is told once, each with their own vault's link.
#[tokio::test]
async fn every_heir_receives_one_notice() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let first = create_vault(&instance, &cookie, "Papers").await;
    let second = create_vault(&instance, &cookie, "Letters").await;
    assert_ne!(
        first.vault_id, second.vault_id,
        "two vaults, so a notice carrying the wrong one is visible"
    );

    let providers = Providers::accepting_all();
    let store = Store::open(directory.path()).expect("the data directory opens");
    let report = activation::notify_heirs(
        &store,
        &pipeline(directory.path()),
        &providers,
        BASE_URL,
        Language::En,
    )
    .expect("the vaults are readable");

    assert_eq!(
        report.len(),
        4,
        "two vaults of two heirs each is four notices, no more and no fewer"
    );
    assert!(
        report
            .iter()
            .all(|n| matches!(n.outcome, Outcome::AcceptedBy(_))),
        "every notice was accepted by a provider"
    );

    let sent = providers.sent();
    assert_eq!(
        sent.len(),
        4,
        "the first provider accepted each one, so none was tried twice"
    );

    for vault in [&first, &second] {
        let expected_link = format!("{BASE_URL}/unlock/{}", vault.vault_id);
        for (heir_name, heir_email) in &vault.heirs {
            let matching: Vec<&(String, Message)> = sent
                .iter()
                .filter(|(_, m)| &m.recipient == heir_email && m.body.contains(&vault.vault_name))
                .collect();
            assert_eq!(
                matching.len(),
                1,
                "{heir_email} got exactly one notice for the vault {:?}",
                vault.vault_name
            );
            let message = &matching[0].1;
            assert!(
                message.body.contains(&expected_link),
                "the notice carries that vault's own unlock link"
            );
            assert!(
                message.body.contains(heir_name),
                "and addresses the heir by the name the owner wrote"
            );
            let other = if vault.vault_id == first.vault_id {
                &second
            } else {
                &first
            };
            assert!(
                !message.body.contains(&other.vault_id),
                "and carries no other vault's id"
            );
        }
    }
}

/// Nothing an heir receives may contain the vault password, the destruction
/// key or a share, in any encoding.
///
/// The notice body is first pinned to a literal built from the catalogue's
/// own sentences with only three substitutions. That is the anchor a refactor
/// cannot move: a template that started interpolating a secret would fail it
/// whether or not the encodings below happened to cover the encoding used.
/// The encoding sweep then runs on top, for the case where a secret reached
/// the notice through one of the three values that *are* substituted.
#[tokio::test]
async fn heir_notice_contains_no_secret() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;

    let providers = Providers::accepting_all();
    let store = Store::open(directory.path()).expect("the data directory opens");
    activation::notify_heirs(
        &store,
        &pipeline(directory.path()),
        &providers,
        BASE_URL,
        Language::En,
    )
    .expect("the vaults are readable");

    let sent = providers.sent();
    assert_eq!(sent.len(), 2, "the fixture's two heirs were each told once");

    let link = format!("{BASE_URL}/unlock/{}", vault.vault_id);
    for (heir_name, heir_email) in &vault.heirs {
        let (_, message) = sent
            .iter()
            .find(|(_, m)| &m.recipient == heir_email)
            .unwrap_or_else(|| panic!("{heir_email} was told"));
        assert_eq!(
            message.body,
            expected_english_notice(heir_name, &vault.vault_name, &link),
            "the notice is the catalogue's sentences with the heir, the vault and the link \
             put in, and nothing else"
        );
    }

    let mut secrets: Vec<(String, String)> = vec![
        ("the vault password".to_string(), vault.password.clone()),
        (
            "the destruction key".to_string(),
            vault.destruction_key.clone(),
        ),
    ];
    for (n, share) in vault.shares.iter().enumerate() {
        secrets.push((format!("share {n}"), share.clone()));
        // Also each field on its own, so a notice quoting the share material
        // without the JSON around it is caught. Two fields are excluded and
        // each is asserted to be the public value it is said to be: a share's
        // `package` is the vault id, which is the unlock address the notice
        // exists to carry, and its `custodian` is the heir's own name, which
        // the greeting uses. An exclusion that started covering anything else
        // fails on the assertion beside it.
        let parsed: serde_json::Value =
            serde_json::from_str(share).expect("a share is serialized JSON");
        assert_eq!(
            parsed["package"].as_str(),
            Some(vault.vault_id.as_str()),
            "the excluded `package` is the vault id and nothing else"
        );
        assert!(
            vault
                .heirs
                .iter()
                .any(|(name, _)| Some(name.as_str()) == parsed["custodian"].as_str()),
            "the excluded `custodian` is one of the heirs' own names and nothing else"
        );
        let object = parsed.as_object().expect("a share is a JSON object");
        for (field, value) in object {
            if field == "package" || field == "custodian" {
                continue;
            }
            for text in flatten(value) {
                if text.len() >= 8 {
                    secrets.push((format!("the `{field}` of share {n}"), text));
                }
            }
        }
    }
    assert!(
        vault.shares.iter().all(|share| secrets
            .iter()
            .any(|(what, value)| { what.starts_with("the `data`") && share.contains(value) })),
        "the share material itself is in the sweep, not only the fields around it"
    );
    assert!(
        secrets.len() >= 8,
        "the sweep carries the password, the destruction key, both whole shares and \
         their material: {} entries",
        secrets.len()
    );

    for (_, message) in &sent {
        let haystack = format!(
            "{}\n{}\n{}",
            message.recipient, message.subject, message.body
        );
        for (what, secret) in &secrets {
            assert!(
                !secret.is_empty(),
                "{what} is not empty, so looking for it means something"
            );

            for (encoding, needle) in encodings(secret) {
                assert!(
                    !haystack.contains(&needle),
                    "the notice to {} carries {what} as {encoding}",
                    message.recipient
                );
            }
        }
    }

    // The sweep only means something if it can see a secret that is there.
    let planted = format!("{}\n{}", "subject", vault.password);
    assert!(
        encodings(&vault.password)
            .iter()
            .any(|(_, needle)| planted.contains(needle)),
        "the sweep finds a vault password placed in a notice, so a clean notice is a result"
    );
}

/// Every form of a secret a notice could carry: as written, hex either case,
/// and both base64 alphabets.
fn encodings(secret: &str) -> Vec<(&'static str, String)> {
    let bytes = secret.as_bytes();
    vec![
        ("itself", secret.to_string()),
        (
            "lowercase hex",
            bytes.iter().map(|b| format!("{b:02x}")).collect(),
        ),
        (
            "uppercase hex",
            bytes.iter().map(|b| format!("{b:02X}")).collect(),
        ),
        ("standard base64", base64(bytes, STANDARD)),
        ("url-safe base64", base64(bytes, URL_SAFE)),
    ]
}

const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL_SAFE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Base64 without padding, so the two alphabets differ in their own
/// characters rather than in a trailing `=`.
fn base64(bytes: &[u8], alphabet: &[u8; 64]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut buffer = [0u8; 3];
        buffer[..chunk.len()].copy_from_slice(chunk);
        let n = u32::from(buffer[0]) << 16 | u32::from(buffer[1]) << 8 | u32::from(buffer[2]);
        for i in 0..chunk.len() + 1 {
            out.push(alphabet[((n >> (18 - 6 * i)) & 0x3f) as usize] as char);
        }
    }
    out
}

/// Every string anywhere in a JSON value, so a share's fields are swept
/// whatever shape the record takes.
fn flatten(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::String(s) => vec![s.clone()],
        serde_json::Value::Array(items) => items.iter().flat_map(flatten).collect(),
        serde_json::Value::Object(fields) => fields.values().flat_map(flatten).collect(),
        other => vec![other.to_string()],
    }
}

/// The English notice, written out in full.
///
/// This duplicates `crates/server/notices/en.json` on purpose. The point of a
/// literal here is that editing the catalogue fails this test and a person
/// reads the new wording; a test that rebuilt the expectation from the same
/// file would pass whatever the file said.
fn expected_english_notice(heir: &str, vault: &str, link: &str) -> String {
    format!(
        "Hello {heir},\n\
         \n\
         The owner of Eternia set up a vault called \"{vault}\" and named you as one of the \
         people who can open it after they are gone. The instance has not heard from them for \
         the period they configured, so that moment has arrived.\n\
         \n\
         Open this page to continue:\n\
         \n\
         {link}\n\
         \n\
         The page alone opens nothing. You and the other people named need to enter your own \
         pieces of the key together, on that one page, in a single sitting. Your piece was \
         given to you when the vault was created; nobody else holds a copy of it and this \
         message does not contain it.\n\
         \n\
         If you no longer have your piece, say so to the others: enough of the remaining \
         pieces may still be enough.\n\
         \n\
         This message was sent by the owner's own Eternia instance. Nobody read it on the way."
    )
}

/// The Spanish notice, subject and body, written out in full.
///
/// It lives in `tests/fixtures/es-notice.txt` rather than inline because this
/// file is checked for Spanish prose (ADR 0010) and the fixture is the one
/// place exempted. It still duplicates `crates/server/notices/es.json`, which
/// is the point: editing the catalogue fails this test and a person reads the
/// new wording.
fn expected_spanish_notice(heir: &str, vault: &str, link: &str) -> (String, String) {
    let raw = include_str!("fixtures/es-notice.txt");
    let (subject, body) = raw
        .trim_end_matches('\n')
        .split_once("\n---\n")
        .expect("the Spanish fixture separates subject from body");
    let body = body
        .replace("{heir}", heir)
        .replace("{vault}", vault)
        .replace("{link}", link);
    (subject.to_string(), body)
}

/// The first provider refusing must not lose an heir: the next one is tried.
#[tokio::test]
async fn notice_falls_back_to_next_mail_provider() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;

    let providers = Providers::accepting_only("backup-mail");
    let store = Store::open(directory.path()).expect("the data directory opens");
    let report = activation::notify_heirs(
        &store,
        &pipeline(directory.path()),
        &providers,
        BASE_URL,
        Language::En,
    )
    .expect("the vaults are readable");

    assert_eq!(report.len(), 2, "both heirs were attempted");
    for notified in &report {
        assert_eq!(
            notified.outcome,
            Outcome::AcceptedBy("backup-mail".to_string()),
            "the second provider is the one that accepted"
        );
    }

    let sent = providers.sent();
    let attempts: Vec<&str> = sent.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(
        attempts,
        vec!["primary-mail", "backup-mail", "primary-mail", "backup-mail"],
        "each heir was offered to the first provider and then, on its refusal, to the second"
    );
    for (_, message) in &sent {
        assert!(
            message
                .body
                .contains(&format!("{BASE_URL}/unlock/{}", vault.vault_id)),
            "the message the second provider got is the same notice, link and all"
        );
    }

    // A refusal is not an input: whether the notice landed cannot be read
    // back out of what a provider said.
    let refusing = Providers::accepting_only("nothing-is-up");
    let lost = activation::notify_heirs(
        &store,
        &pipeline(directory.path()),
        &refusing,
        BASE_URL,
        Language::En,
    )
    .expect("the vaults are readable");
    assert!(
        lost.iter()
            .all(|n| n.outcome == Outcome::RefusedByEveryProvider),
        "with every provider down each heir is reported unreached"
    );
    assert_eq!(
        refusing.sent().len(),
        4,
        "and both providers were tried for each of the two heirs before giving up"
    );
}

/// One vault whose three heirs have the emails `ada@example.org`, `""` and
/// `"   "`. Creation refuses a blank email, so the vault is created with
/// addresses and they are blanked in the stored record, which is what a vault
/// created before that rule holds. Returns the vault id and the report of
/// telling its heirs.
fn notify_vault_with_blank_heirs(
    directory: &std::path::Path,
    providers: &Providers,
) -> (String, Vec<Notified>) {
    let store = Store::open(directory).expect("the data directory opens");
    let emails = ["ada@example.org", "", "   "];
    let heirs: Vec<Heir> = (0..emails.len())
        .map(|i| Heir {
            name: format!("Heir {i}"),
            email: format!("heir{i}@example.org"),
            phone: "+34600000000".to_string(),
        })
        .collect();
    let created = store
        .create_vault(&NewVaultRequest {
            name: "Papers",
            threshold: 2,
            heirs: &heirs,
            created: "2026-11-28",
        })
        .expect("the store creates the vault");

    let path = directory
        .join("vaults")
        .join(format!("{}.json", created.record.id));
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("the record is on disk"))
            .expect("the record is JSON");
    for (heir, email) in record["heirs"]
        .as_array_mut()
        .expect("the record lists its heirs")
        .iter_mut()
        .zip(emails)
    {
        heir["email"] = email.into();
    }
    std::fs::write(&path, serde_json::to_vec_pretty(&record).unwrap())
        .expect("the record is rewritten");
    let report = activation::notify_heirs(
        &store,
        &pipeline(directory),
        providers,
        BASE_URL,
        Language::En,
    )
    .expect("the vaults are readable");
    (created.record.id, report)
}

fn heir_id_by_email(directory: &std::path::Path, vault_id: &str, email: &str) -> String {
    Store::open(directory)
        .expect("the data directory opens")
        .record(vault_id)
        .expect("the vault is readable")
        .heirs
        .into_iter()
        .find(|heir| heir.email == email)
        .expect("the fixture wrote this heir")
        .id
}

/// An heir with no email is handed to no provider, and the report says so
/// rather than claiming a provider accepted or refused them. The heir with
/// an address is still told.
#[tokio::test]
async fn heir_without_an_email_is_sent_no_notice() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let providers = Providers::accepting_all();
    let (vault_id, report) = notify_vault_with_blank_heirs(directory.path(), &providers);

    let sent = providers.sent();
    assert!(
        sent.iter().all(|(_, m)| !m.recipient.trim().is_empty()),
        "a notice was handed to a provider with no address"
    );
    assert_eq!(
        sent.len(),
        1,
        "only the heir with an address was sent a notice"
    );
    assert_eq!(sent[0].1.recipient, "ada@example.org");

    assert_eq!(report.len(), 3, "every heir is reported, told or not");
    for email in ["", "   "] {
        let heir_id = heir_id_by_email(directory.path(), &vault_id, email);
        let outcomes: Vec<&Outcome> = report
            .iter()
            .filter(|n| n.heir_id == heir_id)
            .map(|n| &n.outcome)
            .collect();
        assert_eq!(
            outcomes,
            vec![&Outcome::NoAddress],
            "the heir with email {email:?} is reported as not sent for lack of an address"
        );
    }
}

/// The line logged for an heir with no email says they were not notified,
/// and the line for an heir a provider accepted is the one it always was.
#[tokio::test]
async fn an_heir_without_an_email_is_logged_as_not_notified() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let (vault_id, report) =
        notify_vault_with_blank_heirs(directory.path(), &Providers::accepting_all());
    let line_for = |email: &str| {
        let heir_id = heir_id_by_email(directory.path(), &vault_id, email);
        let notified = report
            .iter()
            .find(|n| n.heir_id == heir_id)
            .expect("every heir is reported");
        (heir_id, activation::log_line(notified))
    };

    for email in ["", "   "] {
        let (heir_id, line) = line_for(email);
        assert_eq!(
            line,
            format!(
                "activation: vault {vault_id} heir {heir_id} has no email address and was not notified"
            )
        );
    }
    let (heir_id, line) = line_for("ada@example.org");
    assert_eq!(
        line,
        format!("activation: vault {vault_id} heir {heir_id} accepted by primary-mail")
    );
}

/// ADR 0016's assumption 5: a check-in after activation closes the unlock
/// addresses again, and they close back to the same answer an unknown id
/// gets.
#[tokio::test]
async fn check_in_after_activation_closes_unlock() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    activate(switch, &clock, &Providers::accepting_all());
    let open = send(&instance, get(&format!("/api/unlock/{}", vault.vault_id))).await;
    assert_eq!(
        open.status(),
        StatusCode::OK,
        "the address is open before the owner reappears, so the closing is the change"
    );

    let response = send(
        &instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/check-in")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .expect("the check-in request is well formed"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK, "the owner checks in");
    assert!(
        !switch.state().activated,
        "the check-in cleared the activation the unlock address reads"
    );

    let unknown = "0123456789abcdef0123456789abcdef";
    let real =
        observable(send(&instance, get(&format!("/api/unlock/{}", vault.vault_id))).await).await;
    let absent = observable(send(&instance, get(&format!("/api/unlock/{unknown}"))).await).await;

    assert_eq!(real.0, 404, "the address is 404 again");
    assert_eq!(real.2, CLOSED_BODY, "with exactly the closed body again");
    assert_eq!(
        real, absent,
        "and indistinguishable from an id no vault has, as before activation"
    );
    assert!(
        Store::open(directory.path())
            .expect("the data directory opens")
            .record(&vault.vault_id)
            .is_ok(),
        "the vault itself survived the check-in: what closed is the address, not the data"
    );
}

/// With `language = "es"` an heir receives Spanish. ADR 0017 scopes the
/// Spanish catalogue as an exception to ADR 0010: it is message content, not
/// code.
#[tokio::test]
async fn heir_notice_uses_configured_language() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let spanish = Config::parse(&config_text(directory.path(), "es"))
        .expect("the Spanish fixture configuration is complete");
    assert_eq!(
        spanish.language,
        Language::Es,
        "the fixture really configures Spanish"
    );

    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;

    let store = Store::open(directory.path()).expect("the data directory opens");
    let link = format!("{BASE_URL}/unlock/{}", vault.vault_id);

    let es = Providers::accepting_all();
    activation::notify_heirs(
        &store,
        &pipeline(directory.path()),
        &es,
        BASE_URL,
        spanish.language,
    )
    .expect("the vaults are readable");
    let en = Providers::accepting_all();
    activation::notify_heirs(
        &store,
        &pipeline(directory.path()),
        &en,
        BASE_URL,
        Language::En,
    )
    .expect("the vaults are readable");

    let (_, spanish_notice) = es
        .sent()
        .into_iter()
        .find(|(_, m)| m.recipient == "ada@example.org")
        .expect("Ada was told in Spanish");
    let (_, english_notice) = en
        .sent()
        .into_iter()
        .find(|(_, m)| m.recipient == "ada@example.org")
        .expect("Ada was told in English");

    let (expected_subject, expected_body) =
        expected_spanish_notice("Ada Lovelace", "Papers", &link);
    assert_eq!(
        spanish_notice.subject, expected_subject,
        "the subject is the Spanish one, word for word"
    );
    assert_eq!(
        spanish_notice.body, expected_body,
        "and so is every word of the body, including the unlock link"
    );
    assert_eq!(
        english_notice.subject, "Eternia: a vault is ready for you to open",
        "and the English one is still the English one, so the two catalogues are not one"
    );
    assert_ne!(
        spanish_notice.body, english_notice.body,
        "the body changed with the language, not only the subject"
    );
    for english_only in ["The page alone opens nothing", "vault", "Hello"] {
        assert!(
            !spanish_notice.body.contains(english_only),
            "no English is left in the Spanish notice: {english_only:?}"
        );
    }
}

/// Activation opens nothing: a vault is opened only when enough heirs bring
/// their pieces together, every time (ADR 0027). The subject is the line every
/// heir reads first, so it must not say otherwise.
#[test]
fn heir_notice_subject_says_ready_not_opened() {
    let link = format!("{BASE_URL}/unlock/vault");
    let english = activation::compose(
        Language::En,
        "ada@example.org",
        "Ada Lovelace",
        "Papers",
        &link,
    );
    let spanish = activation::compose(
        Language::Es,
        "ada@example.org",
        "Ada Lovelace",
        "Papers",
        &link,
    );
    let (spanish_subject, _) = expected_spanish_notice("Ada Lovelace", "Papers", &link);

    assert_eq!(english.subject, "Eternia: a vault is ready for you to open");
    assert_eq!(spanish.subject, spanish_subject);
    for claim in ["opened", "has been open"] {
        assert!(
            !english.subject.contains(claim),
            "the English subject does not say the vault was opened: {claim:?}"
        );
    }
    for claim in ["abierto", "abierta"] {
        assert!(
            !spanish.subject.contains(claim),
            "the Spanish subject does not say the vault was opened: {claim:?}"
        );
    }
}

/// The Spanish interface calls the vault 'bóveda' (ADR 0026: the design
/// system's vocabulary); an heir moving from the notice to the unlock page
/// must not meet a second word for it.
#[test]
fn spanish_notice_calls_the_vault_boveda() {
    let link = format!("{BASE_URL}/unlock/vault");
    let notice = activation::compose(
        Language::Es,
        "ada@example.org",
        "Ada Lovelace",
        "Papers",
        &link,
    );

    for (part, text) in [("subject", &notice.subject), ("body", &notice.body)] {
        assert!(
            !text.to_lowercase().contains("caja fuerte"),
            "the Spanish notice's {part} does not call the vault 'caja fuerte'"
        );
        assert!(
            text.contains("bóveda"),
            "the Spanish notice's {part} calls the vault 'bóveda'"
        );
    }
}

/// The heir pages address the group of heirs as 'ustedes' (Q-050, Q-061);
/// the notice does too, and keeps 'tú' for the one heir it is written to.
#[test]
fn spanish_notice_addresses_the_heirs_as_ustedes() {
    let link = format!("{BASE_URL}/unlock/vault");
    let notice = activation::compose(
        Language::Es,
        "ada@example.org",
        "Ada Lovelace",
        "Papers",
        &link,
    );
    let vosotros = [
        "os", "vosotros", "vosotras", "vuestro", "vuestra", "vuestros", "vuestras", "tenéis",
    ];

    let text = format!("{}\n{}", notice.subject, notice.body).to_lowercase();
    let words: BTreeSet<&str> = text
        .split(|c: char| !c.is_alphabetic())
        .filter(|word| !word.is_empty())
        .collect();
    let found: Vec<&str> = vosotros
        .into_iter()
        .filter(|form| words.contains(form))
        .collect();
    assert!(
        found.is_empty(),
        "the Spanish notice addresses the heirs as vosotros: {found:?}"
    );
}

/// The heirs are told because the schedule said to activate, and for no other
/// reason.
///
/// Every test above calls `notify_heirs` by hand, which would pass just as
/// well if nothing ever called it. This is the join: the events a real tick
/// produces, handed to the code the running instance uses, with every other
/// kind of event shown not to reach the heirs.
#[tokio::test]
async fn heirs_are_told_only_when_the_schedule_activates() {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(days(100));
    let instance = instance(directory.path(), Arc::clone(&clock));
    let cookie = login(&instance).await;
    let vault = create_vault(&instance, &cookie, "Papers").await;
    let switch = instance
        .switch()
        .expect("the fixture configures a pipeline");

    let heirs = eternia_server::runner::Heirs {
        data_directory: directory.path().to_path_buf(),
        pipeline: pipeline(directory.path()),
        language: Language::En,
    };

    // Everything the pipeline does while the owner is merely late.
    let quiet = Providers::accepting_all();
    let mut activations = 0;
    for _ in 0..14 {
        clock.advance(days(1));
        let events = switch.tick(&quiet, BASE_URL, clock.now());
        assert!(
            !events.iter().any(|e| matches!(e, Event::Activate { .. })),
            "the fixture has not reached activation yet at day {}",
            clock.now().as_secs() / DAY
        );
        activations += eternia_server::runner::on_events(&events, &heirs, &quiet, BASE_URL);
    }
    assert_eq!(activations, 0, "no activation has happened");
    assert!(
        quiet
            .sent()
            .iter()
            .all(|(_, m)| m.recipient == "owner@example.org"),
        "everything sent so far went to the owner; no heir has been written to"
    );

    // And now the step expires.
    let firing = Providers::accepting_all();
    let mut events = Vec::new();
    for _ in 0..64 {
        clock.advance(days(1));
        events = switch.tick(&firing, BASE_URL, clock.now());
        if events.iter().any(|e| matches!(e, Event::Activate { .. })) {
            break;
        }
        assert_eq!(
            eternia_server::runner::on_events(&events, &heirs, &firing, BASE_URL),
            0,
            "nothing before the activation told an heir"
        );
    }
    assert_eq!(
        eternia_server::runner::on_events(&events, &heirs, &firing, BASE_URL),
        1,
        "the activation event told the heirs exactly once"
    );

    let sent = firing.sent();
    let to_heirs: Vec<&(String, Message)> = sent
        .iter()
        .filter(|(_, m)| m.recipient != "owner@example.org")
        .collect();
    assert_eq!(
        to_heirs.len(),
        2,
        "both heirs of the one vault were written to, and nobody else"
    );
    for (_, message) in &to_heirs {
        assert!(
            message
                .body
                .contains(&format!("{BASE_URL}/unlock/{}", vault.vault_id)),
            "and each was given the unlock link"
        );
    }
}
