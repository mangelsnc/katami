use eternia_core::{Bundle, DataKey, Document, Error, Share, SplitParams};

const CREATED: &str = "2026-10-19T12:00:00Z";

fn heirs(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

fn documents() -> Vec<Document> {
    vec![
        Document {
            id: "doc-1".into(),
            title: "Bank".into(),
            body: "IBAN ES00 0000 0000 0000".into(),
        },
        Document {
            id: "doc-2".into(),
            title: "Letter".into(),
            body: "A body with accents: ñ, á, 漢字, and a newline\nat the end.".into(),
        },
        Document {
            id: "doc-3".into(),
            title: String::new(),
            body: String::new(),
        },
    ]
}

fn sealed_vault(vault_id: &str, people: &[String], threshold: u8) -> (Bundle, Vec<Share>) {
    let key = DataKey::generate();
    let params = SplitParams {
        package: vault_id,
        custodians: people,
        threshold,
        created: CREATED,
    };
    let shares = eternia_core::split(key.as_bytes(), &params).unwrap();
    let bundle = Bundle::seal(vault_id, &key, &documents(), &shares).unwrap();
    (bundle, shares)
}

fn assert_opaque(error: Error) {
    assert!(
        matches!(error, Error::Decryption),
        "recovery must fail with the one opaque error, got: {error:?}"
    );
}

#[test]
fn any_k_shares_recover_every_document() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-a", &people, 3);

    let mut tried = 0;
    for i in 0..5 {
        for j in (i + 1)..5 {
            for k in (j + 1)..5 {
                let group = [shares[i].clone(), shares[j].clone(), shares[k].clone()];
                let recovered = bundle
                    .recover(&group)
                    .unwrap_or_else(|e| panic!("group {i},{j},{k} should recover: {e}"));
                assert_eq!(recovered, documents(), "group {i},{j},{k}");
                tried += 1;
            }
        }
    }
    assert_eq!(tried, 10, "all 10 groups of 3 out of 5 must be tried");
}

#[test]
fn fewer_than_k_shares_fail() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego"]);
    let (bundle, shares) = sealed_vault("vault-a", &people, 3);

    for pair in [[0, 1], [0, 3], [2, 3]] {
        let group = [shares[pair[0]].clone(), shares[pair[1]].clone()];
        let error = bundle
            .recover(&group)
            .expect_err("2 of 4 shares must not recover a 3-of-4 vault");
        assert_opaque(error);
    }

    assert_opaque(bundle.recover(&[]).expect_err("no share must not recover"));
}

#[test]
fn document_moved_to_another_vault_fails() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let key = DataKey::generate();
    let documents = documents();

    let params = |vault_id: &'static str| SplitParams {
        package: vault_id,
        custodians: &people,
        threshold: 2,
        created: CREATED,
    };
    let shares_a = eternia_core::split(key.as_bytes(), &params("vault-a")).unwrap();
    let shares_b = eternia_core::split(key.as_bytes(), &params("vault-b")).unwrap();

    let a = Bundle::seal("vault-a", &key, &documents, &shares_a).unwrap();
    let mut b = Bundle::seal("vault-b", &key, &documents, &shares_b).unwrap();

    assert_eq!(a.recover(&shares_a[..2]).unwrap(), documents);
    assert_eq!(b.recover(&shares_b[..2]).unwrap(), documents);

    // Same data key, same document ids: only the vault id in the associated
    // data separates the two ciphertexts.
    b.documents = a.documents.clone();

    assert_opaque(
        b.recover(&shares_b[..2])
            .expect_err("a document of vault-a must not open as a document of vault-b"),
    );
}

#[test]
fn swapped_document_ids_fail() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (mut bundle, shares) = sealed_vault("vault-a", &people, 2);

    bundle.documents.swap(0, 1);
    let (first, second) = bundle.documents.split_at_mut(1);
    std::mem::swap(&mut first[0].id, &mut second[0].id);

    assert_opaque(
        bundle
            .recover(&shares[..2])
            .expect_err("two documents with their ids swapped must not open"),
    );
}

#[test]
fn tampered_bundle_fails() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (original, shares) = sealed_vault("vault-a", &people, 2);

    assert_eq!(original.recover(&shares[..2]).unwrap(), documents());

    assert_eq!(original.recover(&shares[..2]).unwrap(), documents());

    // The sealed ciphertext is base64, so each character carries six bits of
    // it: changing one character changes the bytes AES-GCM authenticates.
    let encoded = original.documents[0].sealed.ct.clone().into_bytes();
    let last = encoded.len() - 1;
    assert!(!encoded.is_empty());

    for position in 0..encoded.len() {
        // Trailing padding is not part of the encoded bytes.
        if encoded[position] == b'=' {
            continue;
        }
        let mut altered = encoded.clone();
        altered[position] = b'A' + u8::from(altered[position] == b'A');

        let mut bundle = original.clone();
        bundle.documents[0].sealed.ct = String::from_utf8(altered).unwrap();

        let error = bundle
            .recover(&shares[..2])
            .err()
            .unwrap_or_else(|| panic!("character {position} of {last} must break recovery"));
        assert_opaque(error);
    }
}

#[test]
fn shares_of_another_vault_fail() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (bundle_a, _) = sealed_vault("vault-a", &people, 2);
    let (_, shares_b) = sealed_vault("vault-b", &people, 2);

    assert_opaque(
        bundle_a
            .recover(&shares_b[..2])
            .expect_err("shares of another vault must not recover this bundle"),
    );

    // A second split of the same data key: reconstruction would yield the
    // right key, so only the split the bundle records separates the two.
    let key = DataKey::generate();
    let params = |vault_id: &'static str| SplitParams {
        package: vault_id,
        custodians: &people,
        threshold: 2,
        created: CREATED,
    };
    let shares_c = eternia_core::split(key.as_bytes(), &params("vault-c")).unwrap();
    let shares_d = eternia_core::split(key.as_bytes(), &params("vault-d")).unwrap();
    let bundle_c = Bundle::seal("vault-c", &key, &documents(), &shares_c).unwrap();

    assert_eq!(bundle_c.recover(&shares_c[..2]).unwrap(), documents());
    assert_opaque(
        bundle_c
            .recover(&shares_d[..2])
            .expect_err("shares of another split must not recover, even of the same key"),
    );
}

#[test]
fn bundle_survives_serialization() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego"]);
    let (bundle, shares) = sealed_vault("vault-a", &people, 3);

    let json = serde_json::to_string(&bundle).unwrap();
    let restored: Bundle = serde_json::from_str(&json).unwrap();

    assert_eq!(restored, bundle);
    assert_eq!(restored.recover(&shares[..3]).unwrap(), documents());
}

/// A data key never reaches a log or a panic message through its `Debug`.
///
/// Pinned to the exact text rather than to the absence of key bytes: an
/// empty rendering also hides the key, so absence alone would accept a
/// `Debug` impl that had stopped saying anything, and the next reader would
/// not know a key was being held.
#[test]
fn a_data_key_renders_only_as_redacted() {
    let key = DataKey::generate();
    assert_eq!(format!("{key:?}"), "DataKey(redacted)");

    let key_hex: String = key.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    assert!(!format!("{key:?}").contains(&key_hex));
}
