//! Derivación de claves: contraseña humana -> Master Key -> subclaves.
//!
//! Portado del `crypto_demo.py` de Eternia, con una corrección: el demo derivaba
//! las subclaves como `sha256(master_key || etiqueta)`. Aquí se usa HKDF-SHA256,
//! que es la construcción diseñada para esto y tiene separación de dominio real.

use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{Error, Result};

/// Longitud de las claves simétricas: 256 bits.
pub const KEY_LEN: usize = 32;
/// Longitud del salt de Argon2id: 128 bits.
pub const SALT_LEN: usize = 16;

/// Parámetros de Argon2id. Coinciden con los del diseño original de Eternia
/// (t=3, m=64 MiB, p=4) y forman parte del formato: cambiarlos invalida
/// las bóvedas existentes, así que se versionan junto al fichero.
const ARGON2_TIME_COST: u32 = 3;
const ARGON2_MEMORY_KIB: u32 = 65_536; // 64 MiB
const ARGON2_LANES: u32 = 4;

/// Etiquetas de separación de dominio para HKDF. Cada subclave se deriva con
/// un `info` distinto, de modo que conocer una no dice nada sobre la otra.
const INFO_AUTH: &[u8] = b"eternia:auth-key:v1";
const INFO_VAULT: &[u8] = b"eternia:vault-key:v1";

/// Clave maestra derivada de la contraseña. Se borra de memoria al destruirse.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct MasterKey([u8; KEY_LEN]);

/// Clave de autenticación. No cifra nada: solo demuestra conocimiento de la
/// contraseña sin revelar la clave de la bóveda.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct AuthKey([u8; KEY_LEN]);

/// Clave de cifrado de la bóveda. Nunca sale del dispositivo.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct VaultKey([u8; KEY_LEN]);

macro_rules! key_bytes {
    ($t:ty) => {
        impl $t {
            /// Acceso a los bytes en claro. Usar solo para alimentar primitivas.
            pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
                &self.0
            }
        }
    };
}
key_bytes!(MasterKey);
key_bytes!(AuthKey);
key_bytes!(VaultKey);

/// Genera un salt aleatorio para una bóveda nueva.
pub fn generate_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}

impl MasterKey {
    /// Deriva la clave maestra desde la contraseña con Argon2id.
    ///
    /// Determinista: misma contraseña y mismo salt producen siempre la misma
    /// clave. Es lo que permite abrir la bóveda en otro dispositivo sin
    /// almacenar nada más que el salt.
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

    /// Deriva las dos subclaves independientes vía HKDF-SHA256.
    pub fn split(&self) -> (AuthKey, VaultKey) {
        let hkdf = Hkdf::<Sha256>::new(None, &self.0);

        let mut auth = [0u8; KEY_LEN];
        let mut vault = [0u8; KEY_LEN];

        // expand solo falla con longitudes de salida absurdas; KEY_LEN es válido.
        hkdf.expand(INFO_AUTH, &mut auth)
            .expect("longitud de salida válida para HKDF");
        hkdf.expand(INFO_VAULT, &mut vault)
            .expect("longitud de salida válida para HKDF");

        (AuthKey(auth), VaultKey(vault))
    }
}

impl AuthKey {
    /// Verificador que se puede almacenar junto a la bóveda para detectar
    /// una contraseña incorrecta sin intentar descifrar nada.
    ///
    /// No es un secreto: es la imagen de un hash sobre una clave que ya es
    /// resultado de Argon2id.
    pub fn verifier(&self) -> String {
        use sha2::Digest;
        let digest = Sha256::digest(self.0);
        hex_encode(&digest)
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
