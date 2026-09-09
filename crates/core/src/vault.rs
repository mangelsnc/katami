//! Vault item encryption with AES-256-GCM.

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::keys::VaultKey;

/// AES-GCM nonce length: 96 bits, the size recommended by NIST SP 800-38D.
const NONCE_LEN: usize = 12;

/// An encrypted item, exactly as it is stored on disk.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SealedItem {
    /// Format version, so old vaults can be migrated instead of broken.
    pub v: u8,
    /// Nonce in base64. Unique per encryption operation: reusing a nonce
    /// under the same key breaks GCM catastrophically.
    pub nonce: String,
    /// Ciphertext with the authentication tag appended, in base64.
    pub ct: String,
}

const ITEM_VERSION: u8 = 1;

/// Encrypts a serializable value as a vault item.
///
/// `aad` is authenticated but not encrypted: it travels in the clear and is
/// bound to the ciphertext. It is used to tie an item to its context (for
/// instance the identifier of the package it belongs to), so that moving it
/// somewhere else invalidates authentication.
pub fn seal<T: Serialize>(key: &VaultKey, value: &T, aad: &[u8]) -> Result<SealedItem> {
    let plaintext = serde_json::to_vec(value)
        .map_err(|e| Error::Format(format!("value is not serializable: {e}")))?;

    let cipher = Aes256Gcm::new(key.as_bytes().into());

    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ct = cipher
        .encrypt(
            nonce,
            Payload {
                msg: &plaintext,
                aad,
            },
        )
        .map_err(|_| Error::Decryption)?;

    Ok(SealedItem {
        v: ITEM_VERSION,
        nonce: B64.encode(nonce_bytes),
        ct: B64.encode(ct),
    })
}

/// Decrypts an item and deserializes it.
///
/// Fails if the key is wrong, if the ciphertext was altered, or if `aad` does
/// not match exactly the one used when encrypting.
pub fn open<T: for<'de> Deserialize<'de>>(
    key: &VaultKey,
    item: &SealedItem,
    aad: &[u8],
) -> Result<T> {
    if item.v != ITEM_VERSION {
        return Err(Error::Format(format!(
            "unsupported item version: {}",
            item.v
        )));
    }

    let nonce_bytes = B64
        .decode(&item.nonce)
        .map_err(|e| Error::Format(format!("unreadable nonce: {e}")))?;
    if nonce_bytes.len() != NONCE_LEN {
        return Err(Error::Format(format!(
            "invalid nonce: {} bytes",
            nonce_bytes.len()
        )));
    }
    let ct = B64
        .decode(&item.ct)
        .map_err(|e| Error::Format(format!("unreadable ciphertext: {e}")))?;

    let cipher = Aes256Gcm::new(key.as_bytes().into());
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, Payload { msg: &ct, aad })
        .map_err(|_| Error::Decryption)?;

    serde_json::from_slice(&plaintext)
        .map_err(|e| Error::Format(format!("unexpected content: {e}")))
}
