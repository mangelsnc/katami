//! Store errors.
//!
//! As in the core, the failure that matters is opaque: a wrong vault password
//! and a wrapped key that has been altered produce the same `Opaque`, so a
//! caller learns only that the vault did not open.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// The vault could not be opened. Wrong password or altered data: which
    /// one is deliberately not distinguished.
    Opaque,
    /// The parameters of a new vault are impossible (k, n, or an empty name).
    InvalidVault(String),
    /// No vault with that id lives in this data directory.
    UnknownVault(String),
    /// An opened vault holds no document with that id.
    UnknownDocument(String),
    /// The destruction key does not match the vault's verifier.
    WrongDestructionKey,
    /// The data directory could not be read or written.
    Storage(String),
    /// A stored file is not in the shape this version reads.
    Format(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Opaque => write!(
                f,
                "could not open the vault: the password is wrong or the data has been altered"
            ),
            Self::InvalidVault(msg) => write!(f, "the vault cannot be created: {msg}"),
            Self::UnknownVault(id) => write!(f, "no vault with id {id}"),
            Self::UnknownDocument(id) => write!(f, "no document with id {id}"),
            Self::WrongDestructionKey => write!(f, "the destruction key is not this vault's"),
            Self::Storage(msg) => write!(f, "the data directory could not be used: {msg}"),
            Self::Format(msg) => write!(f, "unreadable stored data: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Storage(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
