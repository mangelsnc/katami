//! Core errors.
//!
//! Cryptographic errors are deliberately opaque: the message does not
//! distinguish "wrong password" from "tampered data", so it gives nothing
//! useful to someone trying to open a vault that is not theirs.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    KeyDerivation(String),
    BadSaltLength { expected: usize, got: usize },
    Decryption,
    Format(String),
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
