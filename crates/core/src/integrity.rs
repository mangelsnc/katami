//! Integrity and freshness of a single share, checkable by its holder alone.
//!
//! The property this module provides, stated precisely: the holder of one
//! share can confirm, offline and without any other share, that the material
//! they hold is byte-for-byte the material handed to them for this split.
//!
//! It is **not** verifiable secret sharing, and it is not a defence against a
//! dishonest dealer: it does not prove the shares are consistent with one
//! another, so it does not prove the set reconstructs the intended secret, and
//! it does not detect an honest commitment to shares of the wrong secret. ADR
//! 0012 records why that adversary is out of scope and what remains.
//!
//! The commitment is a plain hash with no key (ADR 0012). A key travelling
//! with the share it protects would protect nothing, and a key held only by
//! the owner could not be checked by the custodian alone — which is the whole
//! requirement. A commitment binds by collision resistance, not by secrecy.
//!
//! No cryptography is implemented here (ADR 0004): SHA-256 comes from `sha2`
//! and the comparison from `subtle`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// Length of a commitment and of a split id, in bytes.
pub const COMMITMENT_LEN: usize = 32;

/// Domain label of a per-share commitment. Domain separation keeps a digest
/// computed for one purpose from ever being valid for another.
const SHARE_DOMAIN: &[u8] = b"eternia/share-commitment/v1";

/// Domain label of the per-share digest that feeds the split id.
const MATERIAL_DOMAIN: &[u8] = b"eternia/share-material/v1";

/// Domain label of the split id.
const SPLIT_DOMAIN: &[u8] = b"eternia/split-id/v1";

/// A 32-byte hash commitment to one share, or the identifier of a split.
///
/// Public on purpose: it reveals nothing about the secret, so it can be
/// printed next to the share and read out over the phone.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Digest32(#[serde(with = "hex_bytes")] [u8; COMMITMENT_LEN]);

impl Digest32 {
    pub fn from_bytes(bytes: [u8; COMMITMENT_LEN]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; COMMITMENT_LEN] {
        &self.0
    }

    /// Lowercase hex, the form a human copies or reads aloud.
    pub fn to_hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// Equality is constant time: a commitment comparison must not leak, through
/// timing, how much of a forged value matched.
impl PartialEq for Digest32 {
    fn eq(&self, other: &Self) -> bool {
        self.0.ct_eq(&other.0).into()
    }
}

impl Eq for Digest32 {}

/// Hashes one label and one field with a length prefix.
///
/// The prefix is what makes the encoding unambiguous: without it
/// `("ab", "c")` and `("a", "bc")` would hash the same bytes, and two
/// different shares could share a commitment.
fn absorb(hasher: &mut Sha256, field: &[u8]) {
    hasher.update((field.len() as u64).to_be_bytes());
    hasher.update(field);
}

fn digest_of(domain: &[u8], fields: &[&[u8]]) -> Digest32 {
    let mut hasher = Sha256::new();
    absorb(&mut hasher, domain);
    for field in fields {
        absorb(&mut hasher, field);
    }
    Digest32(hasher.finalize().into())
}

/// Per-share digest over the material alone, used only to derive the split id.
///
/// **This is not a commitment, and must not be used as one.** It does not bind
/// the split id, so it cannot tell a fresh share from a stale one; `commit` is
/// the value a custodian checks, and `matches` the way to check it.
///
/// The split id cannot be part of this digest: the id is derived from the
/// shares, so anything feeding it must be computable before the id exists.
///
/// Public so that the separation from the split-id context can be checked from
/// outside the module. That is the one pair the domain label alone protects,
/// and the sharp case is the two-share split: this digest over `(d1, d2)`
/// absorbs exactly the fields `split_id` absorbs for a two-share set whose
/// per-share digests are `d1` and `d2`. Those digests are public values, so a
/// caller can pass them straight in — drop the label and the two values
/// coincide. The share-commitment context stays apart by structure as well as
/// by label: it absorbs three fields where this digest absorbs two.
pub fn material_digest(participant: &[u8], material: &[u8]) -> Digest32 {
    digest_of(MATERIAL_DOMAIN, &[participant, material])
}

/// Derives the identifier of a split from its shares, in the order they were
/// generated.
///
/// Two splits of the same secret get different ids, because the share material
/// is freshly random each time. The owner keeps this id independently: it is
/// what bounds a tamperer who replaces a share together with its commitment,
/// since the substituted pair no longer matches the id the owner holds.
pub fn split_id(materials: &[(&[u8], &[u8])]) -> Digest32 {
    let per_share: Vec<Digest32> = materials
        .iter()
        .map(|(participant, material)| material_digest(participant, material))
        .collect();
    let fields: Vec<&[u8]> = per_share.iter().map(|d| d.0.as_slice()).collect();
    digest_of(SPLIT_DOMAIN, &fields)
}

/// Commits to one share of a split.
///
/// Binding the split id is what gives freshness: material from an earlier
/// split of the same secret commits to a different value, so a stale share is
/// detected rather than silently accepted.
pub fn commit(split: &Digest32, participant: &[u8], material: &[u8]) -> Digest32 {
    digest_of(SHARE_DOMAIN, &[&split.0, participant, material])
}

/// Recomputes the commitment of a share and compares it in constant time.
pub fn matches(expected: &Digest32, split: &Digest32, participant: &[u8], material: &[u8]) -> bool {
    commit(split, participant, material) == *expected
}

mod hex_bytes {
    use super::COMMITMENT_LEN;
    use serde::de::Error as _;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8; COMMITMENT_LEN], s: S) -> Result<S::Ok, S::Error> {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        s.serialize_str(&hex)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; COMMITMENT_LEN], D::Error> {
        let hex = String::deserialize(d)?;
        if hex.len() != COMMITMENT_LEN * 2 {
            return Err(D::Error::custom(format!(
                "expected {} hex characters, got {}",
                COMMITMENT_LEN * 2,
                hex.len()
            )));
        }
        let mut out = [0u8; COMMITMENT_LEN];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                .map_err(|e| D::Error::custom(format!("not hexadecimal: {e}")))?;
        }
        Ok(out)
    }
}
