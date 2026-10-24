//! Documents in a vault: what the password opens, and what the disk shows.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use eternia_core::bundle::{DataKey as BundleKey, Document};
use eternia_core::recovery::{share_to_text, unlock};
use eternia_store::{Heir, NewVault, NewVaultRequest, Store};

const CREATED: &str = "2026-10-21T00:00:00Z";

const TITLE: &str = "Bank account";
const BODY: &str = "IBAN ES00 0000 0000 0000\nSecond line, with accents: ñ, á, 漢字.";

fn heirs(n: usize) -> Vec<Heir> {
    (0..n)
        .map(|i| Heir {
            name: format!("Heir {i}"),
            email: format!("heir{i}@example.org"),
            phone: format!("+3460000000{i}"),
        })
        .collect()
}

fn request<'a>(name: &'a str, threshold: u8, heirs: &'a [Heir]) -> NewVaultRequest<'a> {
    NewVaultRequest {
        name,
        threshold,
        heirs,
        created: CREATED,
    }
}

fn vault(store: &Store, name: &str, threshold: u8, n: usize) -> (NewVault, Vec<Heir>) {
    let people = heirs(n);
    let new = store
        .create_vault(&request(name, threshold, &people))
        .unwrap();
    (new, people)
}

fn every_file(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            every_file(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn document_round_trip_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();

    let (id, password, document_id) = {
        let store = Store::open(dir.path()).unwrap();
        let (new, _) = vault(&store, "Legacy", 3, 5);
        let document_id = store
            .add_document(&new.record.id, new.password.as_str(), TITLE, BODY)
            .unwrap();
        (
            new.record.id.clone(),
            new.password.as_str().to_string(),
            document_id,
        )
    };

    let reopened = Store::open(dir.path()).unwrap();
    let read = reopened
        .read_document(&id, &password, &document_id)
        .unwrap();
    assert_eq!(read.id, document_id);
    assert_eq!(read.title, TITLE);
    assert_eq!(read.body, BODY);

    let listed = reopened.list_documents(&id, &password).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, document_id);
    assert_eq!(listed[0].title, TITLE);

    // Without the vault password nothing is listed and nothing is read.
    assert!(reopened
        .list_documents(&id, "WRONG-SECRET-ENTIRELY")
        .is_err());
    assert!(reopened
        .read_document(&id, "WRONG-SECRET-ENTIRELY", &document_id)
        .is_err());
    assert!(reopened
        .delete_document(&id, "WRONG-SECRET-ENTIRELY", &document_id)
        .is_err());
    assert!(reopened
        .add_document(&id, "WRONG-SECRET-ENTIRELY", "Other", "Other")
        .is_err());
    // The refused add wrote nothing.
    assert_eq!(reopened.list_documents(&id, &password).unwrap().len(), 1);
}

#[test]
fn document_title_and_body_are_not_stored_in_clear() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let (new, _) = vault(&store, "Legacy", 2, 3);

    let document_id = store
        .add_document(&new.record.id, new.password.as_str(), TITLE, BODY)
        .unwrap();

    let needles: Vec<(&str, Vec<u8>)> = vec![
        ("the title", TITLE.as_bytes().to_vec()),
        ("the body", BODY.as_bytes().to_vec()),
        ("the first line of the body", b"IBAN ES00".to_vec()),
        ("the second line of the body", "漢字".as_bytes().to_vec()),
        ("the title base64-encoded", B64.encode(TITLE).into_bytes()),
        ("the body base64-encoded", B64.encode(BODY).into_bytes()),
    ];

    let mut files = Vec::new();
    every_file(dir.path(), &mut files);
    assert!(!files.is_empty(), "the data directory holds no file at all");

    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        for (what, needle) in &needles {
            assert!(
                !bytes.windows(needle.len()).any(|w| w == needle.as_slice()),
                "{what} appears in {}",
                path.display()
            );
        }
    }

    // The search must be able to find something, or it proves nothing: the id
    // is the one field ADR 0015 lets travel in the clear, so it is there.
    let found = files.iter().any(|path| {
        let bytes = std::fs::read(path).unwrap();
        bytes
            .windows(document_id.len())
            .any(|w| w == document_id.as_bytes())
    });
    assert!(
        found,
        "the search finds nothing at all, so it proves nothing"
    );
}

#[test]
fn deleting_a_document_keeps_the_others() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let (new, _) = vault(&store, "Legacy", 2, 3);
    let id = &new.record.id;
    let password = new.password.as_str();

    let first = store.add_document(id, password, "First", "one").unwrap();
    let second = store.add_document(id, password, "Second", "two").unwrap();
    let third = store.add_document(id, password, "Third", "three").unwrap();

    store.delete_document(id, password, &second).unwrap();

    let listed = store.list_documents(id, password).unwrap();
    assert_eq!(
        listed.iter().map(|d| d.id.clone()).collect::<Vec<_>>(),
        vec![first.clone(), third.clone()]
    );
    assert_eq!(
        store.read_document(id, password, &first).unwrap().body,
        "one"
    );
    assert_eq!(
        store.read_document(id, password, &third).unwrap().body,
        "three"
    );
    assert!(store.read_document(id, password, &second).is_err());

    // The deleted document is gone from the disk, not only from the listing.
    let mut files = Vec::new();
    every_file(dir.path(), &mut files);
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        assert!(
            !bytes.windows(second.len()).any(|w| w == second.as_bytes()),
            "the deleted document is still in {}",
            path.display()
        );
    }
}

#[test]
fn document_copied_to_another_vault_does_not_open() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let (source, _) = vault(&store, "Source", 2, 3);
    let (target, _) = vault(&store, "Target", 2, 3);

    let document_id = store
        .add_document(&source.record.id, source.password.as_str(), TITLE, BODY)
        .unwrap();
    store
        .add_document(&target.record.id, target.password.as_str(), "Kept", "kept")
        .unwrap();

    let mut moved = store.bundle(&target.record.id).unwrap();
    let stolen = store.bundle(&source.record.id).unwrap().documents[0].clone();
    assert_eq!(stolen.id, document_id);
    moved.documents.push(stolen);

    let encoded = serde_json::to_vec_pretty(&moved).unwrap();
    std::fs::write(
        dir.path()
            .join("bundles")
            .join(format!("{}.json", target.record.id)),
        encoded,
    )
    .unwrap();

    // Neither the target's password nor the source's opens it there: the
    // associated data binds the ciphertext to the vault it was sealed in.
    assert!(store
        .read_document(&target.record.id, target.password.as_str(), &document_id)
        .is_err());
    assert!(store
        .read_document(&target.record.id, source.password.as_str(), &document_id)
        .is_err());

    // The two vaults hold different data keys, so the rejection above would
    // also follow from the key alone. This second document is sealed under
    // the target's own data key and bound to the source's vault id: only the
    // binding can reject it.
    let target_key = store
        .open_vault(&target.record.id, target.password.as_str())
        .unwrap();
    let mut as_source = store.bundle(&source.record.id).unwrap();
    let smuggled = Document {
        id: "smuggled".into(),
        title: TITLE.into(),
        body: BODY.into(),
    };
    as_source
        .put(
            &BundleKey::from_bytes(target_key.as_bytes()).unwrap(),
            &smuggled,
        )
        .unwrap();

    let mut into_target = store.bundle(&target.record.id).unwrap();
    into_target.documents.push(
        as_source
            .documents
            .iter()
            .find(|d| d.id == "smuggled")
            .unwrap()
            .clone(),
    );
    std::fs::write(
        dir.path()
            .join("bundles")
            .join(format!("{}.json", target.record.id)),
        serde_json::to_vec_pretty(&into_target).unwrap(),
    )
    .unwrap();

    assert!(store
        .read_document(&target.record.id, target.password.as_str(), "smuggled")
        .is_err());

    // And that same ciphertext does open where it was sealed, so the
    // rejection above is the binding and not a broken seal.
    assert_eq!(
        as_source
            .open_one(
                &BundleKey::from_bytes(target_key.as_bytes()).unwrap(),
                "smuggled"
            )
            .unwrap(),
        smuggled
    );

    // The source vault still reads its own copy.
    assert_eq!(
        store
            .read_document(&source.record.id, source.password.as_str(), &document_id)
            .unwrap()
            .body,
        BODY
    );
}

#[test]
fn documents_added_later_are_recovered_by_original_shares() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let (new, _) = vault(&store, "Legacy", 3, 5);
    let id = &new.record.id;
    let password = new.password.as_str();

    let first = store.add_document(id, password, TITLE, BODY).unwrap();
    let second = store
        .add_document(id, password, "Letter", "Dear heir")
        .unwrap();
    let doomed = store
        .add_document(id, password, "Draft", "scratch")
        .unwrap();
    store.delete_document(id, password, &doomed).unwrap();

    let texts: Vec<String> = new.shares[1..4]
        .iter()
        .map(|s| share_to_text(s).unwrap())
        .collect();
    assert_eq!(texts.len(), new.record.threshold as usize);

    let bundle = store.bundle(id).unwrap();
    let recovered = unlock(&bundle, &texts).expect("k shares must recover the vault");

    assert_eq!(recovered.len(), 2);
    let bank = recovered.iter().find(|d| d.id == first).unwrap();
    assert_eq!(bank.title, TITLE);
    assert_eq!(bank.body, BODY);
    let letter = recovered.iter().find(|d| d.id == second).unwrap();
    assert_eq!(letter.title, "Letter");
    assert_eq!(letter.body, "Dear heir");
    assert!(recovered.iter().all(|d| d.id != doomed));

    // k - 1 of the same shares recover nothing.
    assert!(unlock(&bundle, &texts[..2]).is_err());
}

/// Reads every `{"v","nonce","ct"}` object a stored JSON file holds, however
/// deeply it is nested.
fn sealed_items(value: &serde_json::Value, out: &mut Vec<serde_json::Value>) {
    match value {
        serde_json::Value::Object(map) => {
            if map.contains_key("nonce") && map.contains_key("ct") {
                out.push(value.clone());
            }
            for nested in map.values() {
                sealed_items(nested, out);
            }
        }
        serde_json::Value::Array(items) => {
            for nested in items {
                sealed_items(nested, out);
            }
        }
        _ => {}
    }
}

/// A sealed document must be stored as ciphertext, not as the JSON it was
/// serialised from.
///
/// Searching the stored bytes for the title and the body is the complementary
/// guard, and it depends on alignment: the bundle stores base64 of the whole
/// serialised document, so a needle encoded on its own only matches when it
/// happens to begin on a three-byte boundary of the source. Asserting what
/// the ciphertext *is* holds wherever a string lands in it.
#[test]
fn stored_ciphertext_is_not_readable() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let (new, _) = vault(&store, "Legacy", 2, 3);
    store
        .add_document(&new.record.id, new.password.as_str(), TITLE, BODY)
        .unwrap();

    let stored = std::fs::read(
        dir.path()
            .join("bundles")
            .join(format!("{}.json", new.record.id)),
    )
    .expect("the bundle was not written where the store keeps it");
    let bundle: serde_json::Value = serde_json::from_slice(&stored).unwrap();

    let mut items = Vec::new();
    sealed_items(&bundle, &mut items);
    assert!(
        !items.is_empty(),
        "the stored bundle holds no sealed item, so this proves nothing"
    );

    for item in &items {
        let nonce = B64
            .decode(item["nonce"].as_str().expect("the nonce is not a string"))
            .expect("the nonce is not base64");
        assert_eq!(nonce.len(), 12, "the stored nonce is not a GCM nonce");

        let ct = B64
            .decode(item["ct"].as_str().expect("the ciphertext is not a string"))
            .expect("the ciphertext is not base64");
        let as_text = String::from_utf8(ct.clone());
        if let Ok(text) = &as_text {
            assert!(
                serde_json::from_str::<serde_json::Value>(text).is_err(),
                "a stored ciphertext decodes to readable JSON: {text}"
            );
        }
        assert!(
            !ct.windows(TITLE.len()).any(|w| w == TITLE.as_bytes()),
            "a stored ciphertext carries the title in the clear"
        );
    }
}
