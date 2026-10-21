//! What a data directory may hold, and what it may never hold (ADR 0015).

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use eternia_store::{GeneratedSecret, Heir, NewVaultRequest, Store};

const CREATED: &str = "2026-10-19T00:00:00Z";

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

#[test]
fn vault_password_and_k_shares_yield_the_same_data_key() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(5);
    let new = store.create_vault(&request("Legacy", 3, &people)).unwrap();

    let by_password = store
        .open_vault(&new.record.id, new.password.as_str())
        .unwrap();
    assert_eq!(by_password.as_bytes(), new.data_key.as_bytes());

    let quorum: Vec<_> = new.shares[1..4].to_vec();
    assert_eq!(quorum.len(), new.record.threshold as usize);
    for share in &quorum {
        eternia_core::threshold::verify(share).unwrap();
        assert_eq!(share.package, new.record.id);
        assert_eq!(share.split_id, new.record.split_id);
    }
    let by_shares = eternia_core::threshold::combine(&quorum).unwrap();
    assert_eq!(by_shares.as_slice(), new.data_key.as_bytes().as_slice());

    // k - 1 shares must not reconstruct it.
    assert!(eternia_core::threshold::combine(&new.shares[0..2]).is_err());
}

#[test]
fn wrong_password_and_tampered_key_fail_alike() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let wrong_password = store
        .open_vault(&new.record.id, "WRONG-SECRET-ENTIRELY")
        .unwrap_err();

    let mut tampered = new.record.clone();
    let mut ct = B64.decode(&tampered.wrapped_data_key.ct).unwrap();
    ct[0] ^= 0x01;
    tampered.wrapped_data_key.ct = B64.encode(&ct);
    let altered = eternia_store::unwrap_data_key(&tampered, new.password.as_str()).unwrap_err();

    assert_eq!(wrong_password.to_string(), altered.to_string());
    assert!(matches!(wrong_password, eternia_store::Error::Opaque));
    assert!(matches!(altered, eternia_store::Error::Opaque));
}

#[test]
fn invalid_threshold_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    let five = heirs(5);
    assert!(store.create_vault(&request("k below 2", 1, &five)).is_err());
    assert!(store.create_vault(&request("k above n", 6, &five)).is_err());

    let too_many = heirs(256);
    assert!(store
        .create_vault(&request("n above 255", 3, &too_many))
        .is_err());

    // The boundary cases the rejections must not swallow.
    assert!(store.create_vault(&request("k equals 2", 2, &five)).is_ok());
    assert!(store.create_vault(&request("k equals n", 5, &five)).is_ok());
    assert!(store
        .create_vault(&request("n equals 255", 3, &heirs(255)))
        .is_ok());
}

/// Every form a secret could plausibly reach disk in: the characters
/// themselves, their bytes hex-encoded, and their bytes base64-encoded.
fn forms(secret: &[u8]) -> Vec<Vec<u8>> {
    let hex: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    vec![
        secret.to_vec(),
        hex.clone().into_bytes(),
        hex.to_uppercase().into_bytes(),
        B64.encode(secret).into_bytes(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(secret)
            .into_bytes(),
    ]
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
fn no_secret_from_creation_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(4);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let mut needles: Vec<(String, Vec<u8>)> = Vec::new();
    for (what, bytes) in [
        ("vault password", new.password.as_str().as_bytes().to_vec()),
        (
            "destruction key",
            new.destruction_key.as_str().as_bytes().to_vec(),
        ),
        ("data key", new.data_key.as_bytes().to_vec()),
    ] {
        for form in forms(&bytes) {
            needles.push((what.to_string(), form));
        }
    }
    for (i, share) in new.shares.iter().enumerate() {
        let material = B64.decode(&share.data).unwrap();
        for form in forms(&material) {
            needles.push((format!("share {i} material"), form));
        }
        // The share text form: what the owner hands to the heir.
        needles.push((
            format!("share {i} text"),
            serde_json::to_vec(share).unwrap(),
        ));
        needles.push((
            format!("share {i} data field"),
            share.data.clone().into_bytes(),
        ));
    }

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

    // The test would pass vacuously if the needles never matched anything, so
    // it is checked against bytes the record does hold.
    let record = std::fs::read(&files[0]).unwrap();
    for present in [
        new.record.id.as_bytes().to_vec(),
        new.record.name.as_bytes().to_vec(),
        new.record.split_id.to_hex().into_bytes(),
    ] {
        assert!(
            record
                .windows(present.len())
                .any(|w| w == present.as_slice()),
            "the search finds nothing at all, so it proves nothing"
        );
    }
}

#[test]
fn list_returns_created_vaults() {
    let dir = tempfile::tempdir().unwrap();
    let five = heirs(5);
    let three = heirs(3);

    let (first, second) = {
        let store = Store::open(dir.path()).unwrap();
        let a = store.create_vault(&request("Alpha", 3, &five)).unwrap();
        let b = store.create_vault(&request("Beta", 2, &three)).unwrap();
        (a.record, b.record)
    };

    let reopened = Store::open(dir.path()).unwrap();
    let listed = reopened.list().unwrap();
    assert_eq!(listed.len(), 2);

    for expected in [&first, &second] {
        let found = listed
            .iter()
            .find(|v| v.id == expected.id)
            .unwrap_or_else(|| panic!("{} is not listed", expected.name));
        assert_eq!(found.name, expected.name);
        assert_eq!(found.threshold, expected.threshold);
        assert_eq!(found.total, expected.total);
    }
}

#[test]
fn wrong_destruction_key_leaves_vault_intact() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    assert!(store
        .destroy_vault(&new.record.id, "NOT-THE-DESTRUCTION-KEY")
        .is_err());
    // The vault password is not the destruction key either.
    assert!(store
        .destroy_vault(&new.record.id, new.password.as_str())
        .is_err());

    assert!(store.list().unwrap().iter().any(|v| v.id == new.record.id));
    let key = store
        .open_vault(&new.record.id, new.password.as_str())
        .unwrap();
    assert_eq!(key.as_bytes(), new.data_key.as_bytes());
}

#[test]
fn right_destruction_key_removes_vault() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let kept = store.create_vault(&request("Kept", 2, &people)).unwrap();
    let doomed = store.create_vault(&request("Doomed", 2, &people)).unwrap();

    store
        .destroy_vault(&doomed.record.id, doomed.destruction_key.as_str())
        .unwrap();

    let listed = store.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, kept.record.id);
    assert!(store
        .open_vault(&doomed.record.id, doomed.password.as_str())
        .is_err());

    let mut files = Vec::new();
    every_file(dir.path(), &mut files);
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        let needle = doomed.record.id.as_bytes();
        assert!(
            !bytes.windows(needle.len()).any(|w| w == needle),
            "the destroyed vault is still in {}",
            path.display()
        );
        assert!(
            !path.to_string_lossy().contains(&doomed.record.id),
            "the destroyed vault's file is still there: {}",
            path.display()
        );
    }
}

/// The alphabet `generate()` renders a secret in. Repeated here on purpose: a
/// test that read the constant from the code could not catch the code
/// changing it.
const ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Characters needed for 160 bits, given 32 symbols: each one carries
/// log2(32) = 5 bits.
const CHARS_FOR_160_BITS: usize = 32;

fn both_secrets() -> Vec<(&'static str, GeneratedSecret)> {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();
    vec![
        ("vault password", new.password.clone()),
        ("destruction key", new.destruction_key.clone()),
    ]
}

#[test]
fn generated_secret_has_the_entropy_it_claims() {
    for (what, secret) in both_secrets() {
        let drawn = secret.as_str().chars().filter(|c| *c != '-').count();
        assert!(
            drawn >= CHARS_FOR_160_BITS,
            "the {what} carries {} bits, not the 160 claimed: {drawn} characters of {} symbols",
            drawn * 5,
            ALPHABET.len()
        );
    }
}

#[test]
fn generated_secret_uses_only_the_alphabet() {
    for (what, secret) in both_secrets() {
        for c in secret.as_str().chars().filter(|c| *c != '-') {
            assert!(
                ALPHABET.contains(c),
                "the {what} contains {c:?}, which is not in the alphabet"
            );
        }
    }
}
