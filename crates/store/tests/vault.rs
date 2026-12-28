//! The data key of a vault, as every caller reads it (ADR 0015).

use katami_store::{create, unwrap_data_key, Error, Heir, NewVaultRequest};

const CREATED: &str = "2026-10-25T00:00:00Z";

fn heirs(n: usize) -> Vec<Heir> {
    (0..n)
        .map(|i| Heir {
            name: format!("Heir {i}"),
            email: format!("heir{i}@example.org"),
            phone: format!("+3460000000{i}"),
        })
        .collect()
}

fn a_vault(name: &str) -> katami_store::NewVault {
    let people = heirs(5);
    create(&NewVaultRequest {
        name,
        threshold: 3,
        heirs: &people,
        created: CREATED,
    })
    .unwrap()
}

/// Each vault is sealed under its own data key, read through the accessor the
/// sealing path uses.
///
/// Asserted on the bytes `as_bytes` returns rather than on the ciphertext:
/// that accessor is what every caller seals with, and a constant there would
/// put every vault under one key while leaving each vault's record distinct.
#[test]
fn distinct_vaults_use_distinct_data_keys() {
    let keys: Vec<[u8; katami_core::KEY_LEN]> = (0..8)
        .map(|i| *a_vault(&format!("Vault {i}")).data_key.as_bytes())
        .collect();

    let mut distinct = keys.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        keys.len(),
        "eight vaults must yield eight different data keys"
    );

    for key in &keys {
        assert_ne!(
            key,
            &[0u8; katami_core::KEY_LEN],
            "a data key is never the all-zero array"
        );
        assert_ne!(
            key,
            &[1u8; katami_core::KEY_LEN],
            "a data key is never the all-ones array"
        );
    }

    // The accessor returns the key the vault holds, not a fresh constant:
    // the key unwrapped from the stored record reads back as the key creation
    // handed over.
    let one = a_vault("Legacy");
    let recovered = unwrap_data_key(&one.record, one.password.as_str()).unwrap();
    assert_eq!(recovered.as_bytes(), one.data_key.as_bytes());
}

/// A data key never reaches a log or a panic message through its `Debug`,
/// and neither does the record the instance stores and logs freely.
///
/// Pinned to the exact text rather than to the absence of key bytes: an
/// empty rendering also hides the key, so absence alone would accept a
/// `Debug` impl that had stopped saying anything at all. (The literal
/// "DataKey(redacted)" itself contains valid hex pairs, so scanning a
/// rendering for the key's bytes reports matches that are not leaks.)
#[test]
fn a_data_key_renders_only_as_redacted() {
    let vault = a_vault("Legacy");
    assert_eq!(format!("{:?}", vault.data_key), "DataKey(redacted)");

    let record = format!("{:?}", vault.record);
    let key_hex: String = vault
        .data_key
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(
        !record.contains(&key_hex),
        "the stored record must not carry the data key"
    );
}

/// Heirs are told of an activation by email only, and no contact can be added
/// once the vault exists, so an heir without one would never be told.
#[test]
fn an_heir_without_an_email_is_refused() {
    fn request(heirs: &[Heir]) -> NewVaultRequest<'_> {
        NewVaultRequest {
            name: "Legacy",
            threshold: 2,
            heirs,
            created: CREATED,
        }
    }

    let mut people = heirs(2);
    people[1].email = "  ".into();

    assert!(
        matches!(create(&request(&people)), Err(Error::InvalidVault(_))),
        "a vault was created with an heir who has no email"
    );

    people[1].email = "heir1@example.org".into();
    assert!(create(&request(&people)).is_ok());
}

/// The associated data is framed here from a literal, so the label of a
/// persistent format cannot change without this failing.
#[test]
fn wrap_label_is_pinned() {
    let vault = a_vault("Legacy");
    let record = &vault.record;

    let salt: Vec<u8> = (0..record.wrap_salt.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&record.wrap_salt[i..i + 2], 16).unwrap())
        .collect();
    let (_, wrapping) = katami_core::MasterKey::derive(vault.password.as_str(), &salt)
        .unwrap()
        .split();

    let mut aad = Vec::new();
    for field in ["katami/wrapped-data-key/v1", &record.id] {
        aad.extend_from_slice(&(field.len() as u64).to_be_bytes());
        aad.extend_from_slice(field.as_bytes());
    }

    let key: Vec<u8> = katami_core::open(&wrapping, &record.wrapped_data_key, &aad)
        .expect("the data key is not wrapped under the pinned label");
    assert_eq!(key, vault.data_key.as_bytes());
}
