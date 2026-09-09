use eternia_core::{generate_salt, open, seal, MasterKey, SealedItem, SALT_LEN};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Credential {
    title: String,
    seed_phrase: String,
}

fn sample() -> Credential {
    Credential {
        title: "Bitcoin Wallet (Ledger)".into(),
        seed_phrase: "abandon ability able about above absent".into(),
    }
}

const AAD: &[u8] = b"package:spouse";

#[test]
fn same_password_and_salt_produce_the_same_key() {
    let salt = generate_salt();
    let a = MasterKey::derive("MyStrongPassword2026!", &salt).unwrap();
    let b = MasterKey::derive("MyStrongPassword2026!", &salt).unwrap();
    assert_eq!(a.as_bytes(), b.as_bytes());
}

#[test]
fn a_different_salt_produces_a_different_key() {
    let a = MasterKey::derive("same password", &generate_salt()).unwrap();
    let b = MasterKey::derive("same password", &generate_salt()).unwrap();
    assert_ne!(
        a.as_bytes(),
        b.as_bytes(),
        "the salt must make every vault unique"
    );
}

#[test]
fn an_item_survives_a_seal_and_open_round_trip() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let sealed = seal(&vault_key, &sample(), AAD).unwrap();
    let recovered: Credential = open(&vault_key, &sealed, AAD).unwrap();

    assert_eq!(recovered, sample());
}

#[test]
fn a_tampered_ciphertext_is_rejected() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();
    let sealed = seal(&vault_key, &sample(), AAD).unwrap();

    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    let mut raw = B64.decode(&sealed.ct).unwrap();
    raw[0] ^= 0xFF;

    let tampered = SealedItem {
        ct: B64.encode(&raw),
        ..sealed
    };

    let result: Result<Credential, _> = open(&vault_key, &tampered, AAD);
    assert!(result.is_err(), "GCM must detect the tampering");
}

#[test]
fn a_wrong_key_does_not_decrypt() {
    let salt = generate_salt();
    let (_, good) = MasterKey::derive("the right one", &salt).unwrap().split();
    let (_, bad) = MasterKey::derive("the wrong one", &salt).unwrap().split();

    let sealed = seal(&good, &sample(), AAD).unwrap();

    let result: Result<Credential, _> = open(&bad, &sealed, AAD);
    assert!(result.is_err(), "without the right key it is unrecoverable");
}

#[test]
fn hkdf_keeps_the_two_subkeys_independent() {
    let salt = generate_salt();
    let (auth, vault) = MasterKey::derive("pw", &salt).unwrap().split();
    assert_ne!(
        auth.as_bytes(),
        vault.as_bytes(),
        "auth and vault keys must be independent"
    );
}

#[test]
fn the_aad_binds_an_item_to_its_package() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let sealed = seal(&vault_key, &sample(), b"package:spouse").unwrap();

    let result: Result<Credential, _> = open(&vault_key, &sealed, b"package:child");
    assert!(
        result.is_err(),
        "an item must not be relocatable into another package"
    );
}

#[test]
fn every_encryption_uses_a_different_nonce() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let a = seal(&vault_key, &sample(), AAD).unwrap();
    let b = seal(&vault_key, &sample(), AAD).unwrap();

    assert_ne!(a.nonce, b.nonce, "reusing a nonce in GCM is catastrophic");
    assert_ne!(
        a.ct, b.ct,
        "the same content must not produce the same ciphertext"
    );
}

#[test]
fn a_salt_of_the_wrong_length_is_rejected() {
    assert!(MasterKey::derive("pw", &[0u8; 8]).is_err());
    assert!(MasterKey::derive("pw", &[0u8; SALT_LEN]).is_ok());
}

#[test]
fn the_verifier_detects_a_wrong_password() {
    let salt = generate_salt();
    let (good, _) = MasterKey::derive("right", &salt).unwrap().split();
    let (bad, _) = MasterKey::derive("wrong", &salt).unwrap().split();

    assert_ne!(good.verifier(), bad.verifier());

    let (again, _) = MasterKey::derive("right", &salt).unwrap().split();
    assert_eq!(good.verifier(), again.verifier());
}

#[test]
fn an_item_survives_a_json_round_trip() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let sealed = seal(&vault_key, &sample(), AAD).unwrap();
    let on_disk = serde_json::to_string(&sealed).unwrap();
    let loaded: SealedItem = serde_json::from_str(&on_disk).unwrap();

    let recovered: Credential = open(&vault_key, &loaded, AAD).unwrap();
    assert_eq!(recovered, sample());
}
