//! Unlock from whatever the heirs paste in: unordered, unreliable, and judged
//! one input at a time.
//!
//! ADR 0015's `Unlock` section states the rules this implements, and why a
//! subset search is forbidden.

use crate::bundle::{Bundle, Document};
use crate::error::{Error, Result};
use crate::threshold::{self, Share};

/// Versioned so the encoding can change without the lines already in heirs'
/// hands becoming ambiguous: a decoder that does not know a version refuses
/// rather than guessing.
const SHARE_TEXT_PREFIX: &str = "ETERNIA-SHARE-1:";

/// A share as one line of text, for a person to copy and paste.
///
/// Base64url without padding: no whitespace and no `=` in the alphabet. An
/// email client or a printed sheet may still break the line;
/// [`share_from_text`] removes those breaks when it reads the share back.
pub fn share_to_text(share: &Share) -> Result<String> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use base64::Engine;

    let json = serde_json::to_vec(share)
        .map_err(|e| Error::Format(format!("could not encode the share: {e}")))?;
    Ok(format!("{SHARE_TEXT_PREFIX}{}", B64.encode(json)))
}

/// Reads back a share from either form an heir may hold: the compact JSON a
/// [`Share`] serialises to, which is what the owner hands out, or the
/// one-line text form of [`share_to_text`]. Every carriage return and line
/// feed is removed, wherever it falls, because an email client or a printout
/// may break a long key across lines; then surrounding whitespace is trimmed.
/// Any other whitespace inside a text-form share is refused.
pub fn share_from_text(text: &str) -> Result<Share> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use base64::Engine;

    let joined = without_line_breaks(text);
    let line = joined.trim();
    if line.starts_with('{') {
        return serde_json::from_str(line)
            .map_err(|e| Error::Format(format!("unreadable share: {e}")));
    }
    let body = line
        .strip_prefix(SHARE_TEXT_PREFIX)
        .ok_or_else(|| Error::Format("this text is not a share".into()))?;

    if body.chars().any(char::is_whitespace) {
        return Err(Error::Format(
            "a share is a single line with no spaces".into(),
        ));
    }

    let bytes = B64
        .decode(body)
        .map_err(|e| Error::Format(format!("unreadable share: {e}")))?;
    serde_json::from_slice(&bytes).map_err(|e| Error::Format(format!("unreadable share: {e}")))
}

fn without_line_breaks(text: &str) -> String {
    text.chars().filter(|c| !matches!(c, '\r' | '\n')).collect()
}

/// The outcome of an unlock attempt.
///
/// Deliberately one variant: every cause of failure is the same value here,
/// because anything finer would be a per-input oracle (ADR 0015).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnlockFailed;

impl std::fmt::Display for UnlockFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the vault could not be opened with what was entered")
    }
}

impl std::error::Error for UnlockFailed {}

/// Opens a vault from the raw text the heirs entered, each input in either
/// form [`share_from_text`] reads.
///
/// The same share entered twice is one share: counting it twice would let
/// k-1 distinct shares appear to reach the threshold.
pub fn unlock(
    bundle: &Bundle,
    inputs: &[impl AsRef<str>],
) -> std::result::Result<Vec<Document>, UnlockFailed> {
    let mut usable: Vec<Share> = Vec::new();

    for input in inputs {
        let Ok(share) = share_from_text(input.as_ref()) else {
            continue;
        };
        if share.package != bundle.vault_id || share.split_id != bundle.split_id {
            continue;
        }
        if threshold::verify(&share).is_err() {
            continue;
        }
        if usable.iter().any(|kept| kept.data == share.data) {
            continue;
        }
        usable.push(share);
    }

    bundle.recover(&usable).map_err(|_| UnlockFailed)
}
