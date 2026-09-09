//! Core errors.
//!
//! Cryptographic errors are deliberately opaque: the message does not
//! distinguish "wrong password" from "tampered data", so it gives nothing
//! useful to someone trying to open a vault that is not theirs.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// Deriving the key from the password failed.
    KeyDerivation(String),
    /// The salt does not have the length the format expects.
    BadSaltLength { expected: usize, got: usize },
    /// Decryption failed: wrong password or tampered data. Which one is
    /// deliberately not distinguished.
    Decryption,
    /// The decrypted content does not have the expected shape.
    Format(String),
    /// The split or the reconstruction could not be completed.
    Threshold(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyDerivation(msg) => write!(f, "could not derive the key: {msg}"),
            Self::BadSaltLength { expected, got } => {
                write!(f, "invalid salt: expected {expected} bytes, got {got}")
            }
            Self::Decryption => write!(
                f,
                "could not decrypt: the password is wrong or the data has been altered"
            ),
            Self::Format(msg) => write!(f, "invalid format: {msg}"),
            Self::Threshold(msg) => write!(f, "threshold sharing: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
