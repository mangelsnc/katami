//! Eternia cryptographic core.
//!
//! Local encrypted vault and threshold sharing among custodians. No
//! cryptography is implemented here: audited primitives are orchestrated
//! (Argon2id, HKDF-SHA256, AES-256-GCM) — see ADR 0004.

pub mod error;
pub mod keys;
pub mod threshold;
pub mod vault;

pub use error::{Error, Result};
pub use keys::{generate_salt, AuthKey, MasterKey, VaultKey, KEY_LEN, SALT_LEN};
pub use threshold::{combine, split, Share, SplitParams, MAX_CUSTODIANS};
pub use vault::{open, seal, SealedItem};
