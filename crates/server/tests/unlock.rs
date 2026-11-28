//! The heirs' unlock: every input in one request, the vault's documents back
//! as a zip, and nothing else learned from a failure (ADR 0015, ADR 0018).
//!
//! The closed and the failed answers are pinned to literals written here,
//! not imported from the server, so a change on either side fails this file
//! instead of moving with it.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_core::recovery::share_to_text;
use eternia_core::threshold::{split, Share, SplitParams};
use eternia_core::DataKey;
use eternia_server::check_in::ProviderSet;
use eternia_server::config::Config;
use eternia_server::pipeline::{Delivery, Message};
use eternia_server::router;
use eternia_server::router::Instance;
use eternia_server::schedule::Event;
use eternia_server::throttle::{Clock, PinnedClock};
use eternia_store::Store;
use http_body_util::BodyExt;
use tower::ServiceExt;

const USERNAME: &str = "owner";
const PASSWORD: &str = "a-password-only-the-owner-knows";
const BASE_URL: &str = "https://eternia.example";
const DAY: u64 = 86_400;

const CLOSED_BODY: &str = r#"{"message":"not found"}"#;
const FAILED_BODY: &str = r#"{"message":"the vault could not be opened"}"#;
const UNKNOWN_ID: &str = "0123456789abcdef0123456789abcdef";

fn config(data_directory: &Path) -> Config {
    Config::parse(&format!(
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

[[pipeline.notificationPipeline]]
order = 2
provider = "backup-sms"
frequency = "2d"
gracePeriod = "6d"
"#,
        data_directory.display()
    ))
    .expect("the fixture configuration is complete")
}

fn days(n: u64) -> Duration {
    Duration::from_secs(n * DAY)
}

struct AcceptAll;

impl ProviderSet for AcceptAll {
    fn send(&self, _provider_id: &str, _message: &Message) -> Delivery {
        Delivery::Accepted
    }
}

async fn send(instance: &Arc<Instance>, request: Request<Body>) -> Response {
    captured();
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

fn post_unlock(id: &str, inputs: &[String]) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(format!("/api/unlock/{id}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({ "inputs": inputs }).to_string(),
        ))
        .expect("the unlock request is well formed")
}

async fn body_bytes(response: Response) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .expect("the body is readable")
        .to_bytes()
        .to_vec()
}

/// Status, every header in a fixed order, and the body: all a caller sees.
async fn observable(response: Response) -> Observable {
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
    (status, headers, body_bytes(response).await)
}

struct Vault {
    id: String,
    password: String,
    /// The shares exactly as the owner was handed them for the heirs.
    shares: Vec<String>,
}

struct Fixture {
    directory: tempfile::TempDir,
    clock: Arc<PinnedClock>,
    instance: Arc<Instance>,
    cookie: String,
}

impl Fixture {
    async fn new() -> Self {
        captured();
        let directory = tempfile::tempdir().expect("a temporary data directory");
        let clock = Arc::new(PinnedClock::default());
        clock.advance(days(100));
        let instance = Arc::new(
            Instance::with_clock(
                config(directory.path()),
                Arc::clone(&clock) as Arc<dyn Clock>,
            )
            .with_switch()
            .expect("the switch state directory opens"),
        );
        let cookie = login(&instance).await;
        Self {
            directory,
            clock,
            instance,
            cookie,
        }
    }

    /// A vault of three heirs, any two of whom open it.
    async fn vault(&self, name: &str) -> Vault {
        let heirs = ["Ada Lovelace", "Grace Hopper", "Hedy Lamarr"]
            .iter()
            .map(|n| {
                format!(r#"{{"name":"{n}","email":"heir@example.org","phone":"+34600000000"}}"#)
            })
            .collect::<Vec<_>>()
            .join(",");
        let response = send(
            &self.instance,
            Request::builder()
                .method("POST")
                .uri("/api/owner/vaults")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &self.cookie)
                .body(Body::from(format!(
                    r#"{{"name":"{name}","threshold":2,"heirs":[{heirs}]}}"#
                )))
                .expect("the creation request is well formed"),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let parsed: serde_json::Value =
            serde_json::from_slice(&body_bytes(response).await).expect("creation answers JSON");
        Vault {
            id: parsed["vault"]["id"].as_str().expect("an id").to_string(),
            password: parsed["password"].as_str().expect("a password").to_string(),
            shares: parsed["shares"]
                .as_array()
                .expect("the shares")
                .iter()
                .map(|s| s["share"].as_str().expect("share text").to_string())
                .collect(),
        }
    }

    fn add_documents(&self, vault: &Vault, documents: &[(&str, &str)]) {
        let store = Store::open(self.directory.path()).expect("the data directory opens");
        let key = store
            .open_vault(&vault.id, &vault.password)
            .expect("the fixture opens its vault");
        for (title, body) in documents {
            store
                .add_document_with(&vault.id, &key, title, body)
                .expect("the fixture adds its document");
        }
    }

    fn activate(&self) {
        let switch = self.instance.switch().expect("the fixture has a pipeline");
        for _ in 0..64 {
            self.clock.advance(days(1));
            let events = switch.tick(&AcceptAll, BASE_URL, self.clock.now());
            if events.iter().any(|e| matches!(e, Event::Activate { .. })) {
                break;
            }
        }
        assert!(switch.state().activated, "the fixture activates the switch");
    }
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
        .expect("a login sets a cookie")
        .to_str()
        .expect("the cookie is ASCII")
        .split(';')
        .next()
        .expect("name=value")
        .to_string()
}

/// A valid share of `vault_id` from a split its bundle does not record: what
/// an heir holds after the owner has re-split.
fn stale_share(vault_id: &str) -> String {
    let key = DataKey::generate();
    let custodians = vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()];
    let shares = split(
        key.as_bytes(),
        &SplitParams {
            package: vault_id,
            custodians: &custodians,
            threshold: 2,
            created: "2026-01-01",
        },
    )
    .expect("the stale split is valid");
    serde_json::to_string(&shares[0]).expect("a share serializes")
}

/// The archive's entries, name to bytes, read back with the zip crate.
fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip)).expect("the answer is a zip");
    (0..archive.len())
        .map(|i| {
            let mut entry = archive.by_index(i).expect("the entry reads");
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).expect("the entry body reads");
            (
                entry.name().expect("the entry name reads").to_string(),
                bytes,
            )
        })
        .collect()
}

fn sorted_bodies(documents: &[(&str, &str)]) -> Vec<Vec<u8>> {
    let mut bodies: Vec<Vec<u8>> = documents
        .iter()
        .map(|(_, b)| b.as_bytes().to_vec())
        .collect();
    bodies.sort();
    bodies
}

const DOCUMENTS: [(&str, &str); 3] = [
    ("Bank", "IBAN ES00 0000 0000 0000"),
    (
        "Letter",
        "Accents: ñ, á, 漢字.\r\nTrailing space and newline \n",
    ),
    ("Empty", ""),
];

#[tokio::test]
async fn unlock_with_k_inputs_returns_zip_of_every_document() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();

    let response = send(
        &fixture.instance,
        post_unlock(&vault.id, &vault.shares[1..3]),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/zip"
    );
    let disposition = response
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .expect("the zip is offered as a download")
        .to_str()
        .unwrap()
        .to_string();
    assert!(disposition.starts_with("attachment"), "{disposition}");

    let entries = entries(&body_bytes(response).await);
    assert_eq!(
        entries.len(),
        DOCUMENTS.len(),
        "one entry per document, no more"
    );
    let by_name: BTreeMap<String, Vec<u8>> = entries.into_iter().collect();
    for (title, body) in DOCUMENTS {
        assert_eq!(
            by_name.get(&format!("{title}.txt")).map(Vec::as_slice),
            Some(body.as_bytes()),
            "{title} is in the zip byte for byte"
        );
    }
}

#[tokio::test]
async fn unlock_zip_entry_names_are_flat_and_unique() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    let documents = [
        ("Bank", "first bank"),
        ("Bank", "second bank"),
        ("bank", "third bank, other case"),
        ("../../etc/passwd", "parent reference"),
        ("a/b", "forward slash"),
        ("a\\b", "backslash"),
        ("..", "only dots"),
        ("ends with a dot.", "trailing dot"),
        ("", "no title"),
        ("C:\\Windows", "drive letter"),
    ];
    fixture.add_documents(&vault, &documents);
    fixture.activate();

    let response = send(
        &fixture.instance,
        post_unlock(&vault.id, &vault.shares[..2]),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let entries = entries(&body_bytes(response).await);

    let mut bodies: Vec<Vec<u8>> = entries.iter().map(|(_, b)| b.clone()).collect();
    bodies.sort();
    assert_eq!(
        bodies,
        sorted_bodies(&documents),
        "every document has its own entry"
    );

    let mut seen = BTreeSet::new();
    for (name, _) in &entries {
        assert!(!name.is_empty());
        assert!(!name.contains('/'), "{name} has a directory component");
        assert!(!name.contains('\\'), "{name} has a directory component");
        assert!(!name.contains(':'), "{name} names a drive");
        assert!(!name.contains(".."), "{name} carries a parent reference");
        assert!(!name.starts_with('.'), "{name} is hidden or relative");
        assert!(
            seen.insert(name.to_lowercase()),
            "{name} collides with another entry, even ignoring case"
        );
    }
}

/// Microsoft's *Naming Files, Paths, and Namespaces*: names Windows reserves
/// for devices, with or without an extension.
fn is_reserved_on_windows(base: &str) -> bool {
    let base = base.to_uppercase();
    if ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) {
        return true;
    }
    ["COM", "LPT"].iter().any(|device| {
        base.strip_prefix(device).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!(
                (chars.next(), chars.next()),
                (Some('0'..='9' | '¹' | '²' | '³'), None)
            )
        })
    })
}

#[tokio::test]
async fn unlock_zip_entry_names_are_safe_on_windows() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    let documents = [
        ("a*b", "asterisk"),
        ("a?b", "question mark"),
        ("a\"b", "double quote"),
        ("a<b", "less than"),
        ("a>b", "greater than"),
        ("a|b", "pipe"),
        ("a_b", "already an underscore"),
        ("CON", "console"),
        ("prn", "printer"),
        ("Aux.txt", "auxiliary with an extension"),
        ("nul.tar", "null with an extension"),
        ("COM1", "serial port"),
        ("com9.log", "serial port with an extension"),
        ("COM0", "serial port zero"),
        ("Com¹", "serial port superscript"),
        ("LPT1", "parallel port"),
        ("lpt9", "parallel port lower case"),
        ("lpt³.doc", "parallel port superscript"),
        ("COM² ", "serial port superscript with a trailing space"),
        ("Con ", "console with a trailing space"),
        ("CON .txt", "console with a space before the extension"),
        ("_CON", "already prefixed"),
        ("ends with dots...", "trailing dots"),
        ("ends with spaces   ", "trailing spaces"),
        ("mixed . . ", "trailing dots and spaces"),
        ("CONSOLE", "not reserved, only starts like it"),
        ("COM10", "not reserved, two digits"),
    ];
    fixture.add_documents(&vault, &documents);
    fixture.activate();

    let response = send(
        &fixture.instance,
        post_unlock(&vault.id, &vault.shares[..2]),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let entries = entries(&body_bytes(response).await);

    let mut bodies: Vec<Vec<u8>> = entries.iter().map(|(_, b)| b.clone()).collect();
    bodies.sort();
    assert_eq!(
        bodies,
        sorted_bodies(&documents),
        "every document has its own entry"
    );

    let mut seen = BTreeSet::new();
    for (name, _) in &entries {
        for c in ['*', '?', '"', '<', '>', '|'] {
            assert!(!name.contains(c), "{name} carries {c}");
        }
        let base = name.split('.').next().expect("split yields a part");
        assert!(
            !is_reserved_on_windows(base.trim_end_matches(' ')),
            "{name} is a reserved device name on Windows"
        );
        assert!(
            !name.ends_with('.') && !name.ends_with(' '),
            "{name} ends in a dot or a space"
        );
        assert!(
            seen.insert(name.to_lowercase()),
            "{name} collides with another entry, even ignoring case"
        );
    }
    for kept in ["CONSOLE.txt", "COM10.txt"] {
        assert!(
            entries.iter().any(|(name, _)| name == kept),
            "{kept} is not reserved and keeps its name"
        );
    }
}

#[tokio::test]
async fn unlock_ignores_unusable_inputs_among_k_good_ones() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    let other = fixture.vault("Someone else's").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();

    let inputs = vec![
        String::new(),
        vault.shares[0].clone(),
        "I think I lost mine, sorry".to_string(),
        other.shares[1].clone(),
        stale_share(&vault.id),
        vault.shares[2].clone(),
    ];
    let response = send(&fixture.instance, post_unlock(&vault.id, &inputs)).await;

    assert_eq!(response.status(), StatusCode::OK);
    let mut bodies: Vec<Vec<u8>> = entries(&body_bytes(response).await)
        .into_iter()
        .map(|(_, b)| b)
        .collect();
    bodies.sort();
    assert_eq!(bodies, sorted_bodies(&DOCUMENTS));
}

type Observable = (u16, Vec<(String, String)>, Vec<u8>);

struct Failures {
    too_few: Vec<String>,
    stale: Vec<String>,
    garbage: Vec<String>,
    /// One answer per cause: too few, stale split, garbage, not JSON.
    answers: Vec<Observable>,
}

async fn failures(fixture: &Fixture, vault: &Vault) -> Failures {
    let too_few = vec![vault.shares[0].clone(), vault.shares[0].clone()];
    let stale = vec![
        vault.shares[0].clone(),
        stale_share(&vault.id),
        stale_share(&vault.id),
    ];
    let garbage = vec!["not a share".to_string(), String::new(), "{}".to_string()];

    let mut answers = Vec::new();
    for inputs in [&too_few, &stale, &garbage] {
        answers
            .push(observable(send(&fixture.instance, post_unlock(&vault.id, inputs)).await).await);
    }
    let not_json = observable(
        send(
            &fixture.instance,
            Request::builder()
                .method("POST")
                .uri(format!("/api/unlock/{}", vault.id))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("these are not the inputs"))
                .unwrap(),
        )
        .await,
    )
    .await;
    answers.push(not_json);
    Failures {
        too_few,
        stale,
        garbage,
        answers,
    }
}

#[tokio::test]
async fn unlock_failure_is_opaque() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();

    let Failures {
        too_few,
        stale,
        garbage,
        answers,
    } = failures(&fixture, &vault).await;

    let first = &answers[0];
    assert_eq!(first.0, 422);
    assert_eq!(first.2, FAILED_BODY.as_bytes());
    for answer in &answers[1..] {
        assert_eq!(
            answer, first,
            "every failure is the same status, headers and body"
        );
    }
    let body = String::from_utf8(first.2.clone()).unwrap();
    assert!(
        !body.chars().any(|c| c.is_ascii_digit()),
        "the failure states no count: {body}"
    );
    for input in too_few.iter().chain(&stale).chain(&garbage) {
        if !input.is_empty() {
            assert!(!body.contains(input.as_str()), "the failure names an input");
        }
    }
}

/// The closed answer carries only what the router's layers and `closed()`
/// set, so a header a failure has beyond it was added for the attempt.
#[tokio::test]
async fn unlock_failure_headers_match_the_closed_answer() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();

    let (_, closed_headers, _) =
        observable(send(&fixture.instance, get(&format!("/api/unlock/{UNKNOWN_ID}"))).await).await;
    let without_length = |headers: &[(String, String)]| -> Vec<(String, String)> {
        headers
            .iter()
            .filter(|(name, _)| name != header::CONTENT_LENGTH.as_str())
            .cloned()
            .collect()
    };
    let expected = without_length(&closed_headers);

    let answers = failures(&fixture, &vault).await.answers;
    assert_eq!(answers.len(), 4, "one answer per failure cause");
    for (status, headers, body) in &answers {
        assert_eq!(*status, 422);
        assert_eq!(
            without_length(headers),
            expected,
            "a failed unlock carries a header the closed answer does not"
        );
        let lengths: Vec<&str> = headers
            .iter()
            .filter(|(name, _)| name == header::CONTENT_LENGTH.as_str())
            .map(|(_, value)| value.as_str())
            .collect();
        assert_eq!(
            lengths,
            [body.len().to_string()],
            "content-length is the failure body's length"
        );
    }
}

#[tokio::test]
async fn unlock_post_before_activation_answers_as_unknown_id() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    assert_ne!(vault.id, UNKNOWN_ID);
    assert!(
        Store::open(fixture.directory.path())
            .unwrap()
            .bundle(&vault.id)
            .is_ok(),
        "the vault really is on disk, so the closed answer is the gate"
    );

    let shares = vault.shares[..2].to_vec();
    let real = observable(send(&fixture.instance, post_unlock(&vault.id, &shares)).await).await;
    let absent = observable(send(&fixture.instance, post_unlock(UNKNOWN_ID, &shares)).await).await;
    let get_closed =
        observable(send(&fixture.instance, get(&format!("/api/unlock/{UNKNOWN_ID}"))).await).await;

    assert_eq!(real.0, 404);
    assert_eq!(real.2, CLOSED_BODY.as_bytes());
    assert_eq!(
        real, absent,
        "a real vault and no vault answer the same bytes"
    );
    assert_eq!(real, get_closed, "and the POST says what the GET says");
}

/// ADR 0027: the instance keeps no record of an unlock, so a check-in closes
/// a vault the heirs already opened exactly as it closes one they did not.
#[tokio::test]
async fn check_in_after_a_successful_unlock_closes_it_again() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();
    let shares = vault.shares[..2].to_vec();

    let opened = send(&fixture.instance, post_unlock(&vault.id, &shares)).await;
    assert_eq!(opened.status(), StatusCode::OK, "the heirs open the vault");

    let checked_in = send(
        &fixture.instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/check-in")
            .header(header::COOKIE, &fixture.cookie)
            .body(Body::empty())
            .expect("the check-in request is well formed"),
    )
    .await;
    assert_eq!(checked_in.status(), StatusCode::OK, "the owner checks in");

    let real = observable(send(&fixture.instance, post_unlock(&vault.id, &shares)).await).await;
    let absent = observable(send(&fixture.instance, post_unlock(UNKNOWN_ID, &shares)).await).await;
    assert_eq!(
        real, absent,
        "a check-in after a successful unlock did not close the vault"
    );
}

/// Every directory and every file under `root`, files with their bytes.
struct Snapshot {
    directories: BTreeSet<PathBuf>,
    files: BTreeMap<PathBuf, Vec<u8>>,
}

fn snapshot(root: &Path) -> Snapshot {
    let mut directories = BTreeSet::new();
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            let relative = path.strip_prefix(root).unwrap().to_path_buf();
            if path.is_dir() {
                directories.insert(relative);
                pending.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("the file reads");
                files.insert(relative, bytes);
            }
        }
    }
    Snapshot { directories, files }
}

#[tokio::test]
async fn unlock_writes_nothing_to_disk() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();

    let before = snapshot(fixture.directory.path());
    for file in [
        format!("vaults/{}.json", vault.id),
        format!("bundles/{}.json", vault.id),
    ] {
        assert!(
            before.files.contains_key(Path::new(&file)),
            "the snapshot holds {file}, so an empty one cannot pass: {:?}",
            before.files.keys().collect::<Vec<_>>()
        );
    }
    for directory in ["vaults", "bundles"] {
        assert!(
            before.directories.contains(Path::new(directory)),
            "the snapshot holds the {directory} directory, so an empty one cannot pass: {:?}",
            before.directories
        );
    }

    let response = send(
        &fixture.instance,
        post_unlock(&vault.id, &vault.shares[..2]),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    body_bytes(response).await;

    let after = snapshot(fixture.directory.path());
    assert_eq!(
        after.directories, before.directories,
        "no directory was added or removed"
    );
    assert_eq!(
        after.files, before.files,
        "every file is byte-identical and none was added"
    );
}

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Captured {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("never poisoned").clone())
            .expect("tracing writes UTF-8")
    }
}

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("never poisoned")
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
async fn unlock_inputs_never_reach_the_log() {
    let fixture = Fixture::new().await;
    let vault = fixture.vault("Papers").await;
    fixture.add_documents(&vault, &DOCUMENTS);
    fixture.activate();

    let texts: Vec<String> = vault
        .shares
        .iter()
        .map(|share| {
            share_to_text(&serde_json::from_str::<Share>(share).expect("a share in JSON"))
                .expect("a share has a text form")
        })
        .collect();

    let opened = send(
        &fixture.instance,
        post_unlock(&vault.id, &[texts[0].clone(), vault.shares[1].clone()]),
    )
    .await;
    assert_eq!(opened.status(), StatusCode::OK);
    let refused = send(
        &fixture.instance,
        post_unlock(&vault.id, &[vault.shares[2].clone()]),
    )
    .await;
    assert_eq!(refused.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let log = captured().text();
    assert!(
        log.contains("unlock: a vault was opened"),
        "the capture holds the unlock's own event, so an empty one cannot pass:\n{log}"
    );
    for (share, text) in vault.shares.iter().zip(&texts) {
        assert!(
            !log.contains(text.as_str()),
            "the log carries a share in its text form:\n{log}"
        );
        let material: serde_json::Value = serde_json::from_str(share).unwrap();
        let data = material["data"]
            .as_str()
            .expect("a share carries its material");
        assert!(
            !log.contains(share.as_str()),
            "the log carries a share:\n{log}"
        );
        assert!(
            !log.contains(data),
            "the log carries share material:\n{log}"
        );
    }
    for (_, body) in DOCUMENTS.iter().filter(|(_, b)| !b.is_empty()) {
        assert!(!log.contains(body), "the log carries a document:\n{log}");
    }
}
