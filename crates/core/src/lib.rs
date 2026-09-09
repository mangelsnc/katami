//! Núcleo criptográfico de Eternia.
//!
//! Bóveda local cifrada y, más adelante, reparto de umbral entre custodios.
//! Aquí no se implementa criptografía: se orquestan primitivas auditadas
//! (Argon2id, HKDF-SHA256, AES-256-GCM).

pub mod error;
pub mod keys;
pub mod threshold;
pub mod vault;

pub use error::{Error, Result};
pub use keys::{generate_salt, AuthKey, MasterKey, VaultKey, KEY_LEN, SALT_LEN};
pub use threshold::{combine, split, Share, SplitParams, MAX_CUSTODIANS};
pub use vault::{open, seal, SealedItem};
