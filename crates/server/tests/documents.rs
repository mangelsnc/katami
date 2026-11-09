//! A vault's documents over HTTP, for the login session that opened the vault
//! with its password, and a vault's destruction with its destruction key
//! (ADR 0015).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_server::config::Config;
use eternia_server::open_vaults::VAULT_IDLE;
use eternia_server::router;
use eternia_server::router::Instance;
use eternia_server::throttle::PinnedClock;
use http_body_util::BodyExt;
use tower::ServiceExt;

const USERNAME: &str = "owner";
const PASSWORD: &str = "a-password-only-the-owner-knows";

struct Fixture {
    instance: Arc<Instance>,
    clock: Arc<PinnedClock>,
    directory: tempfile::TempDir,
}

fn fixture() -> Fixture {
    let directory = tempfile::tempdir().expect("a temporary data directory");
    let config = Config::parse(&format!(
        r#"
ownerUsername = "{USERNAME}"
ownerPassword = "{PASSWORD}"
dataDirectory = "{}"
publicBaseUrl = "https://eternia.example"
language = "en"
"#,
        directory.path().display()
    ))
    .expect("the fixture configuration is complete");
    let clock = Arc::new(PinnedClock::default());
    clock.advance(Duration::from_secs(1_800_000_000));

    Fixture {
        instance: Arc::new(Instance::with_clock(config, clock.clone())),
        clock,
        directory,
    }
}

struct Answer {
    status: StatusCode,
    body: String,
}

impl Answer {
    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).expect("the body is JSON")
    }
}

async fn send(fixture: &Fixture, request: Request<Body>) -> Response {
    send_to(Arc::clone(&fixture.instance), request).await
}

async fn send_to(instance: Arc<Instance>, request: Request<Body>) -> Response {
    router(instance)
        .oneshot(request)
        .await
        .expect("the router answers every request")
}

async fn answer(response: Response) -> Answer {
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("the body is readable")
        .to_bytes();
    Answer {
        status,
        body: String::from_utf8(bytes.to_vec()).expect("the body is UTF-8"),
    }
}

async fn call(
    fixture: &Fixture,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<serde_json::Value>,
) -> Answer {
    call_on(Arc::clone(&fixture.instance), method, uri, cookie, body).await
}

async fn call_on(
    instance: Arc<Instance>,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<serde_json::Value>,
) -> Answer {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let body = match body {
        Some(json) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    answer(send_to(instance, request.body(body).expect("a well formed request")).await).await
}

async fn login(fixture: &Fixture) -> String {
    let response = send(
        fixture,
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
    assert_eq!(response.status(), StatusCode::OK);
    response
        .headers()
        .get(header::SET_COOKIE)
        .expect("a successful login sets a cookie")
        .to_str()
        .expect("the cookie is ASCII")
        .split(';')
        .next()
        .expect("the cookie has a pair")
        .to_string()
}

fn token_of(cookie: &str) -> &str {
    cookie
        .split_once('=')
        .expect("the cookie is a name=value pair")
        .1
}

async fn logout(fixture: &Fixture, cookie: &str) {
    let out = call(fixture, "POST", "/api/logout", Some(cookie), None).await;
    assert_eq!(out.status, StatusCode::OK);
}

struct Vault {
    id: String,
    password: String,
    destruction_key: String,
}

async fn create_vault(fixture: &Fixture, cookie: &str) -> Vault {
    let out = call(
        fixture,
        "POST",
        "/api/owner/vaults",
        Some(cookie),
        Some(serde_json::json!({
            "name": "Legacy",
            "threshold": 2,
            "heirs": [
                {"name": "Ana", "email": "ana@example.org", "phone": "+34600000001"},
                {"name": "Luis", "email": "luis@example.org", "phone": "+34600000002"},
            ],
        })),
    )
    .await;
    assert_eq!(out.status, StatusCode::CREATED);
    let created = out.json();
    Vault {
        id: created["vault"]["id"].as_str().unwrap().to_string(),
        password: created["password"].as_str().unwrap().to_string(),
        destruction_key: created["destruction_key"].as_str().unwrap().to_string(),
    }
}

async fn open(fixture: &Fixture, cookie: &str, id: &str, password: &str) -> Answer {
    call(
        fixture,
        "POST",
        &format!("/api/owner/vaults/{id}/open"),
        Some(cookie),
        Some(serde_json::json!({ "password": password })),
    )
    .await
}

async fn add(fixture: &Fixture, cookie: &str, id: &str, title: &str, body: &str) -> Answer {
    call(
        fixture,
        "POST",
        &format!("/api/owner/vaults/{id}/documents"),
        Some(cookie),
        Some(serde_json::json!({ "title": title, "body": body })),
    )
    .await
}

async fn list(fixture: &Fixture, cookie: &str, id: &str) -> Answer {
    call(
        fixture,
        "GET",
        &format!("/api/owner/vaults/{id}/documents"),
        Some(cookie),
        None,
    )
    .await
}

async fn read(fixture: &Fixture, cookie: &str, id: &str, document: &str) -> Answer {
    call(
        fixture,
        "GET",
        &format!("/api/owner/vaults/{id}/documents/{document}"),
        Some(cookie),
        None,
    )
    .await
}

async fn delete(fixture: &Fixture, cookie: &str, id: &str, document: &str) -> Answer {
    call(
        fixture,
        "DELETE",
        &format!("/api/owner/vaults/{id}/documents/{document}"),
        Some(cookie),
        None,
    )
    .await
}

async fn destroy(fixture: &Fixture, cookie: &str, id: &str, destruction_key: &str) -> Answer {
    call(
        fixture,
        "POST",
        &format!("/api/owner/vaults/{id}/destroy"),
        Some(cookie),
        Some(serde_json::json!({ "destruction_key": destruction_key })),
    )
    .await
}

/// A vault opened in a session, holding one document.
async fn vault_with_document(fixture: &Fixture, cookie: &str) -> (Vault, String) {
    let vault = create_vault(fixture, cookie).await;
    assert_eq!(
        open(fixture, cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let added = add(fixture, cookie, &vault.id, "Bank", "IBAN ES00").await;
    assert_eq!(added.status, StatusCode::CREATED);
    let document = added.json()["id"].as_str().unwrap().to_string();
    (vault, document)
}

/// The answer to a wrong password, which every not-opened refusal must equal.
async fn wrong_password(fixture: &Fixture, cookie: &str, id: &str) -> Answer {
    let out = open(
        fixture,
        cookie,
        id,
        "AAAAA-AAAAA-AAAAA-AAAAA-AAAAA-AAAAA-AAAAA",
    )
    .await;
    assert_eq!(out.status, StatusCode::FORBIDDEN);
    out
}

fn assert_refused_as(refusal: &Answer, out: &Answer) {
    assert_eq!(out.status, StatusCode::FORBIDDEN, "body: {}", out.body);
    assert_eq!(out.body, refusal.body);
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                out.insert(path, bytes);
            }
        }
    }
    out
}

#[tokio::test]
async fn open_vault_with_wrong_password_fails_opaquely() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let vault = create_vault(&fixture, &cookie).await;

    let wrong = wrong_password(&fixture, &cookie, &vault.id).await;
    assert_refused_as(&wrong, &list(&fixture, &cookie, &vault.id).await);

    let record = fixture
        .directory
        .path()
        .join("vaults")
        .join(format!("{}.json", vault.id));
    let mut stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
    let ct = stored["wrapped_data_key"]["ct"]
        .as_str()
        .unwrap()
        .to_string();
    let flipped = if ct.starts_with('A') { "B" } else { "A" };
    stored["wrapped_data_key"]["ct"] = format!("{flipped}{}", &ct[1..]).into();
    std::fs::write(&record, serde_json::to_vec_pretty(&stored).unwrap()).unwrap();

    let altered = open(&fixture, &cookie, &vault.id, &vault.password).await;
    assert_refused_as(&wrong, &altered);
    assert_refused_as(&wrong, &list(&fixture, &cookie, &vault.id).await);
}

#[tokio::test]
async fn add_then_read_document_unchanged() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let vault = create_vault(&fixture, &cookie).await;
    assert_eq!(
        open(&fixture, &cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NO_CONTENT
    );

    let title = "Cuenta del banco — 漢字 ñ";
    let body = "first\n\nsecond\r\nthird with trailing spaces   \n   ";
    let added = add(&fixture, &cookie, &vault.id, title, body).await;
    assert_eq!(added.status, StatusCode::CREATED);
    let document = added.json()["id"].as_str().unwrap().to_string();
    assert!(!document.is_empty());

    let listed = list(&fixture, &cookie, &vault.id).await;
    assert_eq!(listed.status, StatusCode::OK);
    assert_eq!(
        listed.json(),
        serde_json::json!([{ "id": document, "title": title }])
    );

    let out = read(&fixture, &cookie, &vault.id, &document).await;
    assert_eq!(out.status, StatusCode::OK);
    let read = out.json();
    assert_eq!(read["id"].as_str().unwrap(), document);
    assert_eq!(read["title"].as_str().unwrap().as_bytes(), title.as_bytes());
    assert_eq!(read["body"].as_str().unwrap().as_bytes(), body.as_bytes());

    let unknown = read_unknown(&fixture, &cookie, &vault.id).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}

async fn read_unknown(fixture: &Fixture, cookie: &str, id: &str) -> Answer {
    read(fixture, cookie, id, "00000000000000000000000000000000").await
}

#[tokio::test]
async fn logout_drops_the_vault_key() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &cookie).await;
    assert_eq!(
        read(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::OK
    );
    let held = fixture.instance.open_vaults();
    assert!(held.key(token_of(&cookie), &vault.id).is_some());

    logout(&fixture, &cookie).await;
    assert!(held.key(token_of(&cookie), &vault.id).is_none());

    let cookie = login(&fixture).await;
    let wrong = wrong_password(&fixture, &cookie, &vault.id).await;
    assert_refused_as(&wrong, &read(&fixture, &cookie, &vault.id, &document).await);

    assert_eq!(
        open(&fixture, &cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        read(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn an_opened_vault_closes_after_inactivity() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &cookie).await;
    let wrong = wrong_password(&fixture, &cookie, &vault.id).await;
    let almost = VAULT_IDLE - Duration::from_secs(1);

    fixture.clock.advance(almost);
    assert_eq!(
        read(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::OK
    );

    fixture.clock.advance(almost);
    assert_eq!(
        read(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::OK
    );

    fixture.clock.advance(VAULT_IDLE);
    assert_refused_as(&wrong, &read(&fixture, &cookie, &vault.id, &document).await);
}

#[tokio::test]
async fn an_opened_vault_is_open_only_in_its_session() {
    let fixture = fixture();
    let first = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &first).await;
    let second = login(&fixture).await;
    assert_ne!(first, second);

    let wrong = wrong_password(&fixture, &second, &vault.id).await;
    assert_refused_as(&wrong, &read(&fixture, &second, &vault.id, &document).await);
    assert_eq!(
        read(&fixture, &first, &vault.id, &document).await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn document_endpoints_need_the_open_vault() {
    let fixture = fixture();
    let opener = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &opener).await;
    logout(&fixture, &opener).await;

    let cookie = login(&fixture).await;
    let wrong = wrong_password(&fixture, &cookie, &vault.id).await;
    assert_refused_as(&wrong, &list(&fixture, &cookie, &vault.id).await);
    assert_refused_as(&wrong, &read(&fixture, &cookie, &vault.id, &document).await);
    assert_refused_as(
        &wrong,
        &add(&fixture, &cookie, &vault.id, "Other", "other").await,
    );
    assert_refused_as(
        &wrong,
        &delete(&fixture, &cookie, &vault.id, &document).await,
    );

    assert_eq!(
        open(&fixture, &cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    let listed = list(&fixture, &cookie, &vault.id).await;
    assert_eq!(listed.status, StatusCode::OK);
    assert_eq!(
        listed.json(),
        serde_json::json!([{ "id": document, "title": "Bank" }])
    );

    assert_eq!(
        delete(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        delete(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        list(&fixture, &cookie, &vault.id).await.json(),
        serde_json::json!([])
    );
}

#[tokio::test]
async fn destroy_requires_destruction_key() {
    let fixture = fixture();
    let opener = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &opener).await;
    logout(&fixture, &opener).await;
    let cookie = login(&fixture).await;

    let refused = destroy(&fixture, &cookie, &vault.id, &vault.password).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let listed = call(&fixture, "GET", "/api/owner/vaults", Some(&cookie), None).await;
    assert_eq!(listed.json()[0]["id"].as_str().unwrap(), vault.id);
    assert_eq!(
        open(&fixture, &cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        read(&fixture, &cookie, &vault.id, &document).await.status,
        StatusCode::OK
    );

    logout(&fixture, &cookie).await;
    let fresh = login(&fixture).await;
    let destroyed = destroy(&fixture, &fresh, &vault.id, &vault.destruction_key).await;
    assert_eq!(destroyed.status, StatusCode::NO_CONTENT);

    let listed = call(&fixture, "GET", "/api/owner/vaults", Some(&fresh), None).await;
    assert_eq!(listed.json(), serde_json::json!([]));
    let left: Vec<PathBuf> = snapshot(fixture.directory.path())
        .into_keys()
        .filter(|path| path.to_string_lossy().contains(&vault.id))
        .collect();
    assert!(left.is_empty(), "files of the vault remain: {left:?}");
}

#[tokio::test]
async fn destroying_drops_the_held_key() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &cookie).await;
    let held = fixture.instance.open_vaults();
    assert!(held.key(token_of(&cookie), &vault.id).is_some());

    assert_eq!(
        destroy(&fixture, &cookie, &vault.id, &vault.destruction_key)
            .await
            .status,
        StatusCode::NO_CONTENT
    );
    assert!(held.key(token_of(&cookie), &vault.id).is_none());
    let after = read(&fixture, &cookie, &vault.id, &document).await;
    assert!(
        after.status == StatusCode::NOT_FOUND || after.status == StatusCode::FORBIDDEN,
        "a read after the destroy answered {}",
        after.status
    );
    assert_eq!(
        open(&fixture, &cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn document_and_destroy_endpoints_require_session() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let (vault, document) = vault_with_document(&fixture, &cookie).await;
    let before = snapshot(fixture.directory.path());

    let gate = call(&fixture, "GET", "/api/owner/vaults", None, None).await;
    assert_eq!(gate.status, StatusCode::UNAUTHORIZED);

    let id = &vault.id;
    let routes = [
        (
            "POST",
            format!("/api/owner/vaults/{id}/open"),
            Some(serde_json::json!({ "password": vault.password })),
        ),
        ("GET", format!("/api/owner/vaults/{id}/documents"), None),
        (
            "POST",
            format!("/api/owner/vaults/{id}/documents"),
            Some(serde_json::json!({ "title": "Other", "body": "other" })),
        ),
        (
            "GET",
            format!("/api/owner/vaults/{id}/documents/{document}"),
            None,
        ),
        (
            "DELETE",
            format!("/api/owner/vaults/{id}/documents/{document}"),
            None,
        ),
        (
            "POST",
            format!("/api/owner/vaults/{id}/destroy"),
            Some(serde_json::json!({ "destruction_key": vault.destruction_key })),
        ),
    ];
    for (method, uri, body) in routes {
        for cookie in [None, Some("eternia_session=not-a-session")] {
            let out = call(&fixture, method, &uri, cookie, body.clone()).await;
            assert_eq!(out.status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            assert_eq!(out.body, gate.body, "{method} {uri}");
        }
    }

    assert_eq!(snapshot(fixture.directory.path()), before);
}

fn add_on(
    instance: &Arc<Instance>,
    cookie: &str,
    id: &str,
    n: usize,
) -> tokio::task::JoinHandle<Answer> {
    let instance = Arc::clone(instance);
    let cookie = cookie.to_string();
    let uri = format!("/api/owner/vaults/{id}/documents");
    tokio::spawn(async move {
        call_on(
            instance,
            "POST",
            &uri,
            Some(&cookie),
            Some(serde_json::json!({ "title": format!("Document {n}"), "body": "body" })),
        )
        .await
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_adds_lose_no_document() {
    let fixture = fixture();
    let cookie = login(&fixture).await;
    let vault = create_vault(&fixture, &cookie).await;
    assert_eq!(
        open(&fixture, &cookie, &vault.id, &vault.password)
            .await
            .status,
        StatusCode::NO_CONTENT
    );

    let adds: Vec<_> = (0..32)
        .map(|n| add_on(&fixture.instance, &cookie, &vault.id, n))
        .collect();
    let mut added = Vec::new();
    for add in adds {
        let out = add.await.unwrap();
        assert_eq!(out.status, StatusCode::CREATED, "body: {}", out.body);
        added.push(out.json()["id"].as_str().unwrap().to_string());
    }
    added.sort();
    added.dedup();
    assert_eq!(added.len(), 32);

    let mut listed: Vec<String> = list(&fixture, &cookie, &vault.id)
        .await
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap().to_string())
        .collect();
    listed.sort();
    assert_eq!(listed, added);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_add_racing_a_destroy_leaves_no_file() {
    let fixture = fixture();
    let cookie = login(&fixture).await;

    for _ in 0..20 {
        let vault = create_vault(&fixture, &cookie).await;
        assert_eq!(
            open(&fixture, &cookie, &vault.id, &vault.password)
                .await
                .status,
            StatusCode::NO_CONTENT
        );

        let adds: Vec<_> = (0..8)
            .map(|n| add_on(&fixture.instance, &cookie, &vault.id, n))
            .collect();
        let destroyed = {
            let instance = Arc::clone(&fixture.instance);
            let cookie = cookie.clone();
            let uri = format!("/api/owner/vaults/{}/destroy", vault.id);
            let key = vault.destruction_key.clone();
            tokio::spawn(async move {
                call_on(
                    instance,
                    "POST",
                    &uri,
                    Some(&cookie),
                    Some(serde_json::json!({ "destruction_key": key })),
                )
                .await
            })
        };

        for add in adds {
            let out = add.await.unwrap();
            assert!(
                out.status == StatusCode::CREATED || out.status == StatusCode::NOT_FOUND,
                "an add answered {}: {}",
                out.status,
                out.body
            );
        }
        assert_eq!(destroyed.await.unwrap().status, StatusCode::NO_CONTENT);

        let left: Vec<PathBuf> = snapshot(fixture.directory.path())
            .into_keys()
            .filter(|path| path.to_string_lossy().contains(&vault.id))
            .collect();
        assert!(left.is_empty(), "files of the vault remain: {left:?}");
    }
}
