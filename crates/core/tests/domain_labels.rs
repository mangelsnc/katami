//! The domain labels, pinned from outside the engine.
//!
//! Every label is part of a persistent format. A test that only used the
//! engine's own functions on both sides would accept any label, so each
//! expected value here is built from a literal.

use hkdf::Hkdf;
use katami_core::integrity::{commit, material_digest, split_id};
use katami_core::{
    open, split, Bundle, DataKey, Document, MasterKey, SplitParams, VaultKey, KEY_LEN, SALT_LEN,
};
use sha2::{Digest, Sha256};

/// ADR 0012's framing: an 8-byte big-endian length before each field.
fn framed(fields: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for field in fields {
        out.extend_from_slice(&(field.len() as u64).to_be_bytes());
        out.extend_from_slice(field);
    }
    out
}

fn sha256(fields: &[&[u8]]) -> [u8; 32] {
    Sha256::digest(framed(fields)).into()
}

#[test]
fn commitment_labels_are_pinned() {
    let ana: (&[u8], &[u8]) = (b"Ana", b"material-one");
    let bruno: (&[u8], &[u8]) = (b"Bruno", b"material-two");

    let first = sha256(&[b"katami/share-material/v1", ana.0, ana.1]);
    let second = sha256(&[b"katami/share-material/v1", bruno.0, bruno.1]);
    let split = sha256(&[b"katami/split-id/v1", &first, &second]);
    let commitment = sha256(&[b"katami/share-commitment/v1", &split, ana.0, ana.1]);

    assert_eq!(
        hex::encode(first),
        "934de3321a22e2c898a40891409f62f5d552663e4fb259ba265de548502b375b"
    );
    assert_eq!(
        hex::encode(split),
        "690f8ba4ce0675dfe15746f1572f5d15071db18ac8e8fbf6c01bdaf345e31df0"
    );
    assert_eq!(
        hex::encode(commitment),
        "522922112b7a3ad942ca94162fd34d27a45d47ac1984a362927d477200e8a6f2"
    );

    let derived = split_id(&[ana, bruno]);
    assert_eq!(material_digest(ana.0, ana.1).as_bytes(), &first);
    assert_eq!(derived.as_bytes(), &split);
    assert_eq!(commit(&derived, ana.0, ana.1).as_bytes(), &commitment);
}

#[test]
fn subkey_labels_are_pinned() {
    let master = MasterKey::derive("correct horse battery staple", &[7u8; SALT_LEN]).unwrap();
    let hkdf = Hkdf::<Sha256>::new(None, master.as_bytes());
    let expand = |label: &[u8]| {
        let mut key = [0u8; KEY_LEN];
        hkdf.expand(label, &mut key).unwrap();
        key
    };

    let (auth, vault) = master.split();
    assert_eq!(auth.as_bytes(), &expand(b"katami:auth-key:v1"));
    assert_eq!(vault.as_bytes(), &expand(b"katami:vault-key:v1"));
}

#[test]
fn document_label_is_pinned() {
    let key = DataKey::generate();
    let custodians = ["Ana".to_string(), "Bruno".to_string()];
    let shares = split(
        key.as_bytes(),
        &SplitParams {
            package: "vault-a",
            custodians: &custodians,
            threshold: 2,
            created: "2026-12-28T00:00:00Z",
        },
    )
    .unwrap();
    let document = Document {
        id: "doc-1".into(),
        title: "Bank".into(),
        body: "IBAN ES00 0000 0000 0000".into(),
    };
    let bundle = Bundle::seal("vault-a", &key, std::slice::from_ref(&document), &shares).unwrap();

    let aad = framed(&[b"katami/vault-document/v1", b"vault-a", b"doc-1"]);
    let opened: Document = open(
        &VaultKey::from_bytes(*key.as_bytes()),
        &bundle.documents[0].sealed,
        &aad,
    )
    .expect("the document is not sealed under the pinned label");
    assert_eq!(opened, document);
}
