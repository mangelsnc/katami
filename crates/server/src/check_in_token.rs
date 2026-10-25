//! The check-in token and nothing else (ADR 0016).
//!
//! The characters live in [`counted::Counted`], whose field is private to
//! that module. Outside it the compiler is what forbids reaching them: an
//! accessor written anywhere else in the crate can only call
//! [`counted::Counted::read`], which increments a counter shared by every
//! clone, or [`counted::Counted::ct_eq_bytes`], which folds through
//! `subtle::ConstantTimeEq` and yields no characters. Writing
//! `&self.characters.characters` does not compile.
//!
//! That is what holds the two properties, each proved in `tests/check_in.rs`:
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
//! * **The check-in path reads no character of the stored token.**
//!   `the_check_in_path_reads_no_character_of_the_stored_token` requires the
//!   counter to be unmoved across a rejected and an accepted POST, and
//!   checks that each exit of the type — [`CheckInToken::link`],
//!   `From<CheckInToken> for String` and `Serialize` — moves it by exactly
//!   one. A variable-time comparison has to obtain the characters, so it
//!   moves the counter whichever exit it goes through. An exit added later
//!   needs no inventory to catch it: obtaining a character means calling
//!   [`counted::Counted::read`], and the alternative does not compile.
//!
//!   The counter measures hand-outs, not uses: `read` returns a `&str`
//!   borrowed from `&self`, so one increment can back unbounded reads of the
//!   same borrow. It is a lower bound, which is the direction the property
//!   needs — zero increments means zero characters obtained.
//!
//! What this does **not** cover: an edit inside `mod counted` itself can add
//! a second reader of the field that does not count. Nothing behavioural
//! sees that; the module is kept small so a diff over it is reviewable.
//!
//! [`CheckInLink`] is neither comparable nor printable, so reading a rendered
//! link back takes a deliberate `into_string`. `CheckInToken` prints as a
//! redaction rather than deriving `Debug`, so the state that holds one can
//! stay printable without `{stored:?}` putting the capability in a log.

use rand::Rng;
use serde::{Deserialize, Serialize};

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
    characters: counted::Counted,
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
        self.characters.ct_eq_bytes(offered.as_bytes())
    }

    /// The link the owner opens. Opening it shows a confirmation page and
    /// checks nobody in; only its button's POST does (ADR 0016).
    pub fn link(&self, base_url: &str) -> CheckInLink {
        CheckInLink(format!(
            "{}/check-in/{}",
            base_url.trim_end_matches('/'),
            self.characters.read()
        ))
    }

    /// How often this token's characters have been read, counting every
    /// clone. The check-in path must never move it: see
    /// `the_check_in_path_reads_no_character_of_the_stored_token`.
    pub fn characters_read(&self) -> u64 {
        self.characters.reads()
    }
}

/// Equal tokens are tokens with the same characters; how often each has been
/// read is not part of the value.
///
/// This compares in variable time, which is safe here and not in
/// [`CheckInToken::matches`]: both sides are tokens the instance already
/// holds, so there is no guess for the timing to leak against.
impl PartialEq for CheckInToken {
    fn eq(&self, other: &Self) -> bool {
        self.characters.read() == other.characters.read()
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
            characters: counted::Counted::new(characters),
        }
    }
}

impl From<CheckInToken> for String {
    fn from(token: CheckInToken) -> Self {
        token.characters.read().to_string()
    }
}

/// The characters, and the count of how often they have been handed out.
///
/// The field is private to this module, so every route to it outside the
/// module is one of the two functions below and the compiler rejects the
/// rest. An edit *inside* the module can still add an uncounted reader; see
/// the file's own documentation.
mod counted {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    use subtle::ConstantTimeEq;

    #[derive(Clone)]
    pub struct Counted {
        characters: String,
        reads: Arc<AtomicU64>,
    }

    impl Counted {
        pub fn new(characters: String) -> Self {
            Self {
                characters,
                reads: Arc::new(AtomicU64::new(0)),
            }
        }

        /// The only route to the characters. Shared by every clone, so a test
        /// holding a copy of the stored token sees what the request path did
        /// with it.
        pub fn read(&self) -> &str {
            self.reads.fetch_add(1, Ordering::Relaxed);
            &self.characters
        }

        /// Folds the characters against `offered` without yielding any of
        /// them, which is why it does not count.
        ///
        /// `ConstantTimeEq` for slices returns early when the two lengths
        /// differ, so it is constant time only in the length it is given.
        /// That is harmless here because a token is always `TOKEN_BYTES`
        /// bytes hex encoded, a width that is public by construction. Should
        /// a token ever become variable length, this stops hiding how much
        /// of a guess was right and needs replacing.
        pub fn ct_eq_bytes(&self, offered: &[u8]) -> bool {
            self.characters.as_bytes().ct_eq(offered).into()
        }

        pub fn reads(&self) -> u64 {
            self.reads.load(Ordering::Relaxed)
        }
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
