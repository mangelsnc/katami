//! Key derivation: human password -> master key -> subkeys.

use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use rand::Rng;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{Error, Result};

/// Length of the symmetric keys: 256 bits.
pub const KEY_LEN: usize = 32;
/// Length of the Argon2id salt: 128 bits.
pub const SALT_LEN: usize = 16;

/// Argon2id parameters. They are part of the vault format: changing them
/// invalidates existing vaults, so they are versioned along with the file.
const ARGON2_TIME_COST: u32 = 3;
const ARGON2_MEMORY_KIB: u32 = 65_536; // 64 MiB
const ARGON2_LANES: u32 = 4;

/// Domain separation labels for HKDF. Each subkey is derived with a different
/// `info`, so knowing one says nothing about the other.
const INFO_AUTH: &[u8] = b"eternia:auth-key:v1";
const INFO_VAULT: &[u8] = b"eternia:vault-key:v1";

/// Master key derived from the password. Wiped from memory when dropped.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct MasterKey([u8; KEY_LEN]);

/// Authentication key. It encrypts nothing: it only proves knowledge of the
/// password without revealing the vault key.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct AuthKey([u8; KEY_LEN]);

/// Vault encryption key. It never leaves the device.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct VaultKey([u8; KEY_LEN]);

macro_rules! key_bytes {
    ($t:ty) => {
        impl $t {
            /// Access to the raw bytes. Use only to feed primitives.
            pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
                &self.0
            }
        }
    };
}
key_bytes!(MasterKey);
key_bytes!(AuthKey);
key_bytes!(VaultKey);

impl VaultKey {
    /// Builds a sealing key from key material that did not come from a
    /// password, such as a vault's randomly generated data key (ADR 0015).
    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }
}

/// Generates a random salt for a new vault.
pub fn generate_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    rand::rng().fill_bytes(&mut salt);
    salt
}

impl MasterKey {
    /// Derives the master key from the password with Argon2id.
    ///
    /// Deterministic: the same password and salt always produce the same key.
    /// That is what allows opening the vault on another device while storing
    /// nothing but the salt.
    pub fn derive(password: &str, salt: &[u8]) -> Result<Self> {
        if salt.len() != SALT_LEN {
            return Err(Error::BadSaltLength {
                expected: SALT_LEN,
                got: salt.len(),
            });
        }

        let params = Params::new(
            ARGON2_MEMORY_KIB,
            ARGON2_TIME_COST,
            ARGON2_LANES,
            Some(KEY_LEN),
        )
        .map_err(|e| Error::KeyDerivation(e.to_string()))?;

        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

        let mut out = [0u8; KEY_LEN];
        argon2
            .hash_password_into(password.as_bytes(), salt, &mut out)
            .map_err(|e| Error::KeyDerivation(e.to_string()))?;

        Ok(Self(out))
    }

    /// Derives the two independent subkeys via HKDF-SHA256 (RFC 5869), the
    /// construction designed for this: it gives real domain separation, which
    /// hashing the master key together with a label does not.
    pub fn split(&self) -> (AuthKey, VaultKey) {
        let hkdf = Hkdf::<Sha256>::new(None, &self.0);

        let mut auth = [0u8; KEY_LEN];
        let mut vault = [0u8; KEY_LEN];

        // expand only fails for absurd output lengths; KEY_LEN is valid.
        hkdf.expand(INFO_AUTH, &mut auth)
            .expect("valid HKDF output length");
        hkdf.expand(INFO_VAULT, &mut vault)
            .expect("valid HKDF output length");

        (AuthKey(auth), VaultKey(vault))
    }
}

impl AuthKey {
    /// Verifier that can be stored next to the vault to detect a wrong
    /// password without attempting to decrypt anything.
    ///
    /// It is not a secret: it is the image of a hash over a key that is
    /// already the output of Argon2id.
    pub fn verifier(&self) -> String {
        use sha2::Digest;
        let digest = Sha256::digest(self.0);
        hex_encode(&digest)
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
