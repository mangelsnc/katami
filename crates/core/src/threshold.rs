//! Splitting a secret among custodians with a k-of-n threshold.
//!
//! The algorithm comes from `vsss-rs` over GF(256) (ADR 0009): no finite field
//! arithmetic is implemented here. What this module adds is the metadata that
//! makes a share usable years after generating it — who holds it, which
//! package it belongs to, how many are needed — plus its serialization.
//!
//! Plain Shamir sharing does not authenticate: an altered share yields a wrong
//! secret instead of an error. Verifiable sharing is what fixes that.

use serde::{Deserialize, Serialize};
use vsss_rs::Gf256;
use zeroize::Zeroize;

use crate::error::{Error, Result};

/// Maximum number of custodians. GF(256) imposes it: participant identifiers
/// are a single byte and 0 is reserved.
pub const MAX_CUSTODIANS: u8 = 255;

/// Share format version, so the format can migrate without invalidating the
/// shares already in the custodians' hands.
const SHARE_VERSION: u8 = 1;

/// A share exactly as it is handed to a custodian.
///
/// The metadata travels in the clear on purpose: a custodian must be able to
/// read what their share is about without gathering the group. It reveals
/// nothing about the secret.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Share {
    pub v: u8,
    /// Identifier of the package the split secret belongs to.
    pub package: String,
    /// Custodian name as the owner wrote it. It lets a person recognise their
    /// own share; it is not a cryptographic identity.
    pub custodian: String,
    /// How many shares are needed to reconstruct.
    pub threshold: u8,
    /// How many were handed out in total.
    pub total: u8,
    /// Generation date in ISO-8601. Context for the custodian: it tells them
    /// whether their share belongs to the current split.
    pub created: String,
    /// The share material itself, in base64. Includes the participant id.
    pub data: String,
}

/// Parameters of a split.
#[derive(Debug, Clone)]
pub struct SplitParams<'a> {
    pub package: &'a str,
    /// Custodian names. Their count determines `n`.
    pub custodians: &'a [String],
    /// How many shares are needed to reconstruct.
    pub threshold: u8,
    /// Generation date in ISO-8601. The caller supplies it so this module is
    /// not tied to a clock and tests can pin it.
    pub created: &'a str,
}

/// Splits a secret among the given custodians.
///
/// Returns one share per custodian, in the same order.
pub fn split(secret: &[u8], params: &SplitParams<'_>) -> Result<Vec<Share>> {
    let total = params.custodians.len();

    if secret.is_empty() {
        return Err(Error::Threshold("the secret is empty".into()));
    }
    if total < 2 {
        return Err(Error::Threshold(
            "at least 2 custodians are needed for splitting to mean anything".into(),
        ));
    }
    if total > MAX_CUSTODIANS as usize {
        return Err(Error::Threshold(format!(
            "at most {MAX_CUSTODIANS} custodians, {total} were given"
        )));
    }
    if params.threshold < 2 {
        return Err(Error::Threshold(
            "a threshold of 1 splits nothing: any single share would open the secret".into(),
        ));
    }
    if params.threshold as usize > total {
        return Err(Error::Threshold(format!(
            "threshold {} is greater than the number of custodians ({total}): it would be unrecoverable",
            params.threshold
        )));
    }

    let raw = Gf256::split_bytes(params.threshold as usize, total, secret, rand::rng())
        .map_err(|e| Error::Threshold(format!("could not split: {e}")))?;

    Ok(raw
        .into_iter()
        .zip(params.custodians)
        .map(|(data, custodian)| Share {
            v: SHARE_VERSION,
            package: params.package.to_string(),
            custodian: custodian.clone(),
            threshold: params.threshold,
            total: total as u8,
            created: params.created.to_string(),
            data: encode(&data),
        })
        .collect())
}

/// Reconstructs the secret from a group of shares.
///
/// Fails if they do not reach the threshold, if they mix different packages,
/// or if the material is inconsistent.
pub fn combine(shares: &[Share]) -> Result<Vec<u8>> {
    let first = shares
        .first()
        .ok_or_else(|| Error::Threshold("no share was provided".into()))?;

    // Mixing packages would produce a silently wrong result: better to reject
    // it than to return garbage that looks like a secret.
    if let Some(other) = shares.iter().find(|s| s.package != first.package) {
        return Err(Error::Threshold(format!(
            "the shares belong to different packages: '{}' and '{}'",
            first.package, other.package
        )));
    }
    if let Some(other) = shares.iter().find(|s| s.threshold != first.threshold) {
        return Err(Error::Threshold(format!(
            "the shares declare different thresholds: {} and {}",
            first.threshold, other.threshold
        )));
    }
    if shares.iter().any(|s| s.v != SHARE_VERSION) {
        return Err(Error::Threshold(
            "some shares use an unsupported format version".into(),
        ));
    }

    if shares.len() < first.threshold as usize {
        return Err(Error::Threshold(format!(
            "{} shares are needed and only {} are present",
            first.threshold,
            shares.len()
        )));
    }

    let mut decoded = Vec::with_capacity(shares.len());
    for s in shares {
        decoded.push(decode(&s.data)?);
    }

    // Two shares from the same custodian add no information and interpolation
    // fails in an unclear way, so it is caught here.
    let mut ids: Vec<u8> = decoded.iter().filter_map(|d| d.first().copied()).collect();
    ids.sort_unstable();
    let unique = ids.len();
    ids.dedup();
    if ids.len() != unique {
        return Err(Error::Threshold(
            "there are duplicate shares: each one must come from a different custodian".into(),
        ));
    }

    let secret = Gf256::combine_bytes(&decoded[..])
        .map_err(|e| Error::Threshold(format!("could not reconstruct: {e}")))?;

    decoded.iter_mut().for_each(|d| d.zeroize());

    Ok(secret)
}

fn encode(bytes: &[u8]) -> String {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    B64.encode(bytes)
}

fn decode(s: &str) -> Result<Vec<u8>> {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    B64.decode(s)
        .map_err(|e| Error::Threshold(format!("unreadable share: {e}")))
}
