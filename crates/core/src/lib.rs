//! Eternia cryptographic core.
//!
//! Local encrypted vault and threshold sharing among custodians. No
//! cryptography is implemented here: audited primitives are orchestrated
//! (Argon2id, HKDF-SHA256, AES-256-GCM) — see ADR 0004.

pub mod bundle;
pub mod error;
pub mod integrity;
pub mod keys;
pub mod recovery;
pub mod threshold;
pub mod vault;

pub use bundle::{Bundle, DataKey, Document, SealedDocument};
pub use error::{Error, Result};
pub use integrity::{Digest32, COMMITMENT_LEN};
pub use keys::{generate_salt, AuthKey, MasterKey, VaultKey, KEY_LEN, SALT_LEN};
pub use recovery::{share_from_text, share_to_text, unlock, UnlockFailed};
pub use threshold::{combine, split, verify, Share, SplitParams, MAX_CUSTODIANS};
pub use vault::{open, seal, SealedItem};
