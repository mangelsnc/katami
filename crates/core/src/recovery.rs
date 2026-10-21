//! Unlock from whatever the heirs paste in.
//!
//! On the unlock page every heir fills one input with the line of text they
//! were given (ADR 0015). What arrives is unordered and unreliable: blanks,
//! text that is not a share at all, a share of an older split of the same
//! vault, a share damaged in transcription, the same share pasted twice.
//! Combining the inputs as given would fail the whole unlock on one bad entry
//! even when enough good shares are present.
//!
//! So each input is judged on its own and the bad ones are dropped. The
//! commitment of ADR 0012 is what makes that possible without reconstructing:
//! [`crate::threshold::verify`] takes one share and nothing else. Subsets are
//! never tried until one decrypts — that would be combinatorial and would
//! bypass the check this rests on.
//!
//! What comes back out says nothing. One error for every cause, naming no
//! input, no count of usable inputs and no threshold: an heir told that three
//! of their five inputs were good learns the threshold by bisection.

use crate::bundle::{Bundle, Document};
use crate::error::{Error, Result};
use crate::threshold::{self, Share};

/// Prefix of the one-line text form of a share.
///
/// Versioned so the encoding can change without the lines already in heirs'
/// hands becoming ambiguous: a decoder that does not know a version refuses
/// rather than guessing.
const SHARE_TEXT_PREFIX: &str = "ETERNIA-SHARE-1:";

/// A share as one line of text, for a person to copy and paste.
///
/// Base64url without padding over the share's JSON: the alphabet has no
/// whitespace and no `=`, so the whole line survives an email client, a
/// password manager field and a printed sheet without a break being introduced
/// or silently absorbed.
pub fn share_to_text(share: &Share) -> Result<String> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use base64::Engine;

    let json = serde_json::to_vec(share)
        .map_err(|e| Error::Format(format!("could not encode the share: {e}")))?;
    Ok(format!("{SHARE_TEXT_PREFIX}{}", B64.encode(json)))
}

/// Reads back a share from its one-line text form.
///
/// Rejects anything else: a missing or unknown prefix, any whitespace inside
/// the line, a body that is not base64url, and bytes that are not a share.
/// Surrounding whitespace is trimmed first, because a copy from an email
/// almost always carries some.
pub fn share_from_text(text: &str) -> Result<Share> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use base64::Engine;

    let line = text.trim();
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

/// The outcome of an unlock attempt.
///
/// Deliberately one variant: three different causes — too few usable inputs,
/// inputs of another vault, a set that does not reconstruct — are the same
/// value here. Anything finer would be a per-input oracle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnlockFailed;

impl std::fmt::Display for UnlockFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the vault could not be opened with what was entered")
    }
}

impl std::error::Error for UnlockFailed {}

/// Opens a vault from the raw text the heirs entered.
///
/// An input is kept only if it decodes as a share, passes
/// [`crate::threshold::verify`], names this vault and belongs to its current
/// split. The same share entered twice is one share: counting it twice would
/// let k-1 distinct shares appear to reach the threshold.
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
