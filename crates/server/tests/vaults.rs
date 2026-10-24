//! The owner's vault endpoints, driven in process against a real data
//! directory.
//!
//! What these hold is ADR 0015's central property: the vault password, the
//! destruction key and the shares exist in exactly one response, and the
//! instance keeps nothing that could show them again.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::response::Response;
use eternia_server::config::Config;
use eternia_server::router;
use eternia_server::router::Instance;
use http_body_util::BodyExt;
use tower::ServiceExt;

const USERNAME: &str = "owner";
const PASSWORD: &str = "a-password-only-the-owner-knows";

struct Fixture {
    instance: Arc<Instance>,
    _directory: tempfile::TempDir,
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

    Fixture {
        instance: Arc::new(Instance::new(config)),
        _directory: directory,
    }
}

async fn send(instance: &Arc<Instance>, request: Request<Body>) -> Response {
    router(Arc::clone(instance))
        .oneshot(request)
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

async fn session_of(instance: &Arc<Instance>) -> String {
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

fn create_body(name: &str, threshold: u8, heirs: usize) -> String {
    let heirs: Vec<String> = (0..heirs)
        .map(|i| {
            format!(
                r#"{{"name":"Heir {i}","email":"heir{i}@example.org","phone":"+34600000{i:02}"}}"#
            )
        })
        .collect();
    format!(
        r#"{{"name":"{name}","threshold":{threshold},"heirs":[{}]}}"#,
        heirs.join(",")
    )
}

async fn create(instance: &Arc<Instance>, cookie: &str, body: String) -> Response {
    send(
        instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/vaults")
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .expect("the create request is well formed"),
    )
    .await
}

async fn list(instance: &Arc<Instance>, cookie: &str) -> Response {
    send(
        instance,
        Request::builder()
            .uri("/api/owner/vaults")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .expect("the list request is well formed"),
    )
    .await
}

#[tokio::test]
async fn create_vault_returns_secrets_once() {
    let fixture = fixture();
    let cookie = session_of(&fixture.instance).await;

    let response = create(&fixture.instance, &cookie, create_body("Legacy", 2, 3)).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created: serde_json::Value =
        serde_json::from_str(&body_of(response).await).expect("the response is JSON");

    let password = created["password"].as_str().expect("a vault password");
    let destruction_key = created["destruction_key"]
        .as_str()
        .expect("a destruction key");
    let shares = created["shares"].as_array().expect("one share per heir");
    assert_eq!(shares.len(), 3, "three heirs, three shares");
    assert_ne!(password, destruction_key);

    let mut secrets = vec![password.to_string(), destruction_key.to_string()];
    for (i, share) in shares.iter().enumerate() {
        assert_eq!(
            share["heir"].as_str().expect("a named heir"),
            format!("Heir {i}")
        );
        secrets.push(
            share["share"]
                .as_str()
                .expect("the share itself")
                .to_string(),
        );
    }

    let listed = body_of(list(&fixture.instance, &cookie).await).await;
    for secret in &secrets {
        assert!(
            !listed.contains(secret.as_str()),
            "the listing hands back a secret: {listed}"
        );
    }

    // The data directory is the other place a secret could survive: ADR 0015
    // says none of them is written, so the bytes on disk must not hold one.
    let mut on_disk = String::new();
    for entry in walk(fixture._directory.path()) {
        on_disk.push_str(&std::fs::read_to_string(&entry).unwrap_or_default());
    }
    assert!(!on_disk.is_empty(), "the vault was not written at all");
    for secret in &secrets {
        assert!(
            !on_disk.contains(secret.as_str()),
            "a secret survives in the data directory"
        );
    }
}

fn walk(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let entries = std::fs::read_dir(root).expect("the data directory is readable");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[tokio::test]
async fn create_vault_rejects_k_above_n() {
    let fixture = fixture();
    let cookie = session_of(&fixture.instance).await;

    let too_high = create(&fixture.instance, &cookie, create_body("Impossible", 4, 3)).await;
    assert_eq!(too_high.status(), StatusCode::BAD_REQUEST);

    let too_low = create(&fixture.instance, &cookie, create_body("Trivial", 1, 3)).await;
    assert_eq!(too_low.status(), StatusCode::BAD_REQUEST);

    let listed = body_of(list(&fixture.instance, &cookie).await).await;
    assert_eq!(listed, "[]", "a refused vault must not be written");

    let allowed = create(&fixture.instance, &cookie, create_body("Legacy", 3, 3)).await;
    assert_eq!(
        allowed.status(),
        StatusCode::CREATED,
        "k equal to n is the boundary, and it is allowed"
    );
}

#[tokio::test]
async fn vault_endpoints_require_session() {
    let fixture = fixture();

    let anonymous_list = send(
        &fixture.instance,
        Request::builder()
            .uri("/api/owner/vaults")
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(anonymous_list.status(), StatusCode::UNAUTHORIZED);

    let anonymous_create = send(
        &fixture.instance,
        Request::builder()
            .method("POST")
            .uri("/api/owner/vaults")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(create_body("Smuggled", 2, 3)))
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(anonymous_create.status(), StatusCode::UNAUTHORIZED);

    let forged = send(
        &fixture.instance,
        Request::builder()
            .uri("/api/owner/vaults")
            .header(
                header::COOKIE,
                format!("{}={}", eternia_server::COOKIE_NAME, "0".repeat(64)),
            )
            .body(Body::empty())
            .expect("the request is well formed"),
    )
    .await;
    assert_eq!(forged.status(), StatusCode::UNAUTHORIZED);

    let cookie = session_of(&fixture.instance).await;
    assert_eq!(
        list(&fixture.instance, &cookie).await.status(),
        StatusCode::OK,
        "the same request with a session is served"
    );
    assert_eq!(
        body_of(list(&fixture.instance, &cookie).await).await,
        "[]",
        "the refused create wrote nothing"
    );
}

#[tokio::test]
async fn a_created_vault_appears_in_the_listing() {
    let fixture = fixture();
    let cookie = session_of(&fixture.instance).await;

    create(&fixture.instance, &cookie, create_body("Legacy", 2, 3)).await;

    let listed: serde_json::Value =
        serde_json::from_str(&body_of(list(&fixture.instance, &cookie).await).await)
            .expect("the listing is JSON");
    let vaults = listed.as_array().expect("the listing is an array");
    assert_eq!(vaults.len(), 1);
    assert_eq!(vaults[0]["name"], "Legacy");
    assert_eq!(vaults[0]["threshold"], 2);
    assert_eq!(vaults[0]["total"], 3);
}

/// Two people may legitimately share a name, so the owner is never asked to
/// invent one. What keeps their shares apart is the identifier the instance
/// assigns each heir.
#[tokio::test]
async fn two_heirs_sharing_a_name_stay_distinct() {
    let fixture = fixture();
    let cookie = session_of(&fixture.instance).await;

    let body = r#"{"name":"Legacy","threshold":2,"heirs":[
        {"name":"José","email":"jose@example.org","phone":"+34600000001"},
        {"name":"José","email":"jose2@example.org","phone":"+34600000002"}
    ]}"#;
    let response = create(&fixture.instance, &cookie, body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let created: serde_json::Value =
        serde_json::from_str(&body_of(response).await).expect("the response is JSON");
    let shares = created["shares"].as_array().expect("one share per heir");
    assert_eq!(shares.len(), 2);

    let ids: Vec<&str> = shares
        .iter()
        .map(|s| s["heir_id"].as_str().expect("an identifier per heir"))
        .collect();
    assert_ne!(ids[0], ids[1], "two heirs with one name got one identifier");
    assert!(
        ids.iter().all(|id| !id.is_empty()),
        "an empty identifier distinguishes nothing"
    );

    for share in shares {
        assert_eq!(
            share["heir"].as_str().expect("a named heir"),
            "José",
            "the name the owner wrote is kept as written"
        );
    }

    // The identifier is also what the record keeps, so a later run addresses
    // the same two people rather than one.
    let stored = std::fs::read_to_string(
        fixture
            ._directory
            .path()
            .join("vaults")
            .join(format!("{}.json", created["vault"]["id"].as_str().unwrap())),
    )
    .expect("the vault record is on disk");
    for id in &ids {
        assert!(stored.contains(id), "the record lost an heir identifier");
    }
}
