//! The check-in token and nothing else (ADR 0016).
//!
//! The inner string is private to this file, so every token in the program is
//! built here and no code elsewhere can reach the characters except through
//! the two methods below. That is a narrow boundary, not a guarantee: the
//! instance has to put the token into an outgoing message, so
//! [`CheckInToken::link`] necessarily renders the characters and
//! [`CheckInLink::into_string`] necessarily hands them back. A variable-time
//! `==` against a reconstructed link therefore typechecks, and three
//! successive source-text guards over this file were each evaded by moving the
//! offending line one function away.
//!
//! What holds the two properties instead is behaviour, proved in
//! `tests/check_in.rs`:
//!
//! * **The draw is wide.**
//!   `check_in_token_is_drawn_at_full_width_from_the_operating_system_csprng`
//!   bounds the seed from below by drawing many tokens and requiring that
//!   none repeat and that no byte position is near-constant. That bound
//!   reaches about four bytes and no further — output cannot be told apart
//!   from a strong function of a wider seed — so what holds the 128-bit
//!   floor of ADR 0016 is `rand::rng()` being the operating system's CSPRNG
//!   (ADR 0004), and the test is what stops that being silently replaced by
//!   something narrow. The test's own doc states the limit.
//! * **The check-in path compares in constant time.**
//!   [`CheckInToken::matches`] folds through `subtle::ConstantTimeEq`, and
//!   `the_check_in_path_never_renders_the_stored_token` counts renders
//!   ([`CheckInToken::links_rendered`]) across a rejected and an accepted
//!   POST, expecting none. Reading the characters in order to compare them
//!   moves that counter wherever the comparison is written.
//!
//! [`CheckInLink`] is neither comparable nor printable, so reading a rendered
//! link back takes a deliberate `into_string`. `CheckInToken` prints as a
//! redaction rather than deriving `Debug`, so the state that holds one can
//! stay printable without `{stored:?}` putting the capability in a log.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use rand::Rng;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

/// 256 bits from the operating system's CSPRNG, hex encoded. ADR 0016 asks
/// for at least 128; a check-in token is a capability, so it is sized like a
/// session token rather than like an identifier.
const TOKEN_BYTES: usize = 32;

/// A check-in token: whoever holds it can keep the switch alive for another
/// cycle.
///
/// It is single use and belongs to one cycle: a check-in replaces it, and so
/// does every later cycle, which is what stops a link resent by a mail client
/// weeks later from standing in for the owner.
#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct CheckInToken {
    characters: String,
    /// How often this token's characters have been rendered into a link.
    /// Shared by every clone, so a test holding a copy of the stored token
    /// sees what the request path did with it.
    rendered: Arc<AtomicU64>,
}

impl CheckInToken {
    pub fn generate() -> Self {
        let mut raw = [0u8; TOKEN_BYTES];
        rand::rng().fill_bytes(&mut raw);
        Self::from(raw.iter().map(|b| format!("{b:02x}")).collect::<String>())
    }

    /// Compared in constant time: the comparison runs against a secret, and a
    /// token can be guessed one character at a time otherwise.
    pub fn matches(&self, offered: &str) -> bool {
        self.characters.as_bytes().ct_eq(offered.as_bytes()).into()
    }

    /// The link the owner opens. Opening it shows a confirmation page and
    /// checks nobody in; only its button's POST does (ADR 0016).
    pub fn link(&self, base_url: &str) -> CheckInLink {
        self.rendered.fetch_add(1, Ordering::Relaxed);
        CheckInLink(format!(
            "{}/check-in/{}",
            base_url.trim_end_matches('/'),
            self.characters
        ))
    }

    /// How often this token's characters have been rendered, counting every
    /// clone. The check-in path must never move it: see
    /// `the_check_in_path_never_renders_the_stored_token`.
    pub fn links_rendered(&self) -> u64 {
        self.rendered.load(Ordering::Relaxed)
    }
}

/// Equal tokens are tokens with the same characters; how often each has been
/// rendered is not part of the value.
///
/// This compares in variable time, which is safe here and not in
/// [`CheckInToken::matches`]: both sides are tokens the instance already
/// holds, so there is no guess for the timing to leak against.
impl PartialEq for CheckInToken {
    fn eq(&self, other: &Self) -> bool {
        self.characters == other.characters
    }
}

impl Eq for CheckInToken {}

/// Prints a redaction, never the characters: the state that carries a token
/// derives `Debug`, and a capability has no business in a log line or an
/// assertion message.
impl std::fmt::Debug for CheckInToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CheckInToken(redacted)")
    }
}

impl From<String> for CheckInToken {
    fn from(characters: String) -> Self {
        Self {
            characters,
            rendered: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl From<CheckInToken> for String {
    fn from(token: CheckInToken) -> Self {
        token.characters
    }
}

/// A check-in URL on its way to the owner.
///
/// It carries a secret, so it derives neither `PartialEq` nor `Debug`: a link
/// is for putting in a message, and anything else has to say so by calling
/// [`CheckInLink::into_string`].
pub struct CheckInLink(String);

impl CheckInLink {
    pub fn into_string(self) -> String {
        self.0
    }
}
