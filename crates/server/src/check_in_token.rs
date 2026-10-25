//! The check-in token and nothing else (ADR 0016).
//!
//! This module is deliberately a closed boundary rather than a convenience:
//! the inner string is private to the file, so every token in the program is
//! built here and no caller elsewhere can read its characters. Two properties
//! follow from that shape instead of from a convention:
//!
//! * **A token can only be drawn from the operating system's CSPRNG**, because
//!   [`CheckInToken::generate`] is the only constructor and the only code that
//!   can reach the field lives in this file. A derivation added anywhere else
//!   cannot produce a `CheckInToken` at all.
//! * **A token is compared against an offered string only by
//!   [`CheckInToken::matches`]**, which folds through
//!   `subtle::ConstantTimeEq`. The type has no accessor returning its
//!   characters, so the early-exit `==` that leaks a token one byte at a time
//!   does not typecheck. The derived `PartialEq` compares two tokens the
//!   instance already holds, which no caller can supply a guess to.
//!
//! [`CheckInToken::link`] is the one way the characters leave the type, and
//! it hands them to a [`CheckInLink`], which is neither comparable nor
//! printable: reading it back takes a deliberate `into_string`.
//!
//! `check_in_token_is_drawn_from_the_operating_system_csprng` in
//! `tests/check_in.rs` reads this whole file against an allow-list of
//! identifiers, which is only workable because the file stays this small.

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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckInToken(String);

impl CheckInToken {
    pub fn generate() -> Self {
        let mut raw = [0u8; TOKEN_BYTES];
        rand::rng().fill_bytes(&mut raw);
        Self(raw.iter().map(|b| format!("{b:02x}")).collect())
    }

    /// Compared in constant time: the comparison runs against a secret, and a
    /// token can be guessed one character at a time otherwise.
    pub fn matches(&self, offered: &str) -> bool {
        self.0.as_bytes().ct_eq(offered.as_bytes()).into()
    }

    /// The link the owner opens. Opening it shows a confirmation page and
    /// checks nobody in; only its button's POST does (ADR 0016).
    pub fn link(&self, base_url: &str) -> CheckInLink {
        CheckInLink(format!(
            "{}/check-in/{}",
            base_url.trim_end_matches('/'),
            self.0
        ))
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
