//! The instance's storage layer: vaults on a data directory the caller owns.
//!
//! The one property this crate exists to keep is ADR 0018's remaining
//! confidentiality claim: a copy of the data directory yields ciphertext,
//! wrapped keys and verifiers, and nothing that opens a vault. No vault
//! password, destruction key, data key or share is ever written.
//!
//! No cryptography is implemented here (ADR 0004): every primitive comes from
//! `eternia-core`, which orchestrates audited ones.

pub mod document;
pub mod error;
pub mod secret;
pub mod vault;

mod store;

pub use document::DocumentSummary;
pub use error::{Error, Result};
pub use secret::{GeneratedSecret, Verifier};
pub use store::Store;
pub use vault::{
    create, unwrap_data_key, DataKey, Heir, NewVault, NewVaultRequest, RecordedHeir, VaultRecord,
    VaultSummary,
};
