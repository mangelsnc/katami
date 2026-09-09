//! Cifrado de items de la bóveda con AES-256-GCM.
//!
//! Cada item se cifra por separado con su propio nonce. GCM autentica: si un
//! solo bit del ciphertext cambia, el descifrado falla en vez de devolver
//! basura.

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::keys::VaultKey;

/// Longitud del nonce de AES-GCM: 96 bits, el tamaño recomendado.
const NONCE_LEN: usize = 12;

/// Un item cifrado, tal y como se guarda en disco.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SealedItem {
    /// Versión del formato, para poder migrar sin romper bóvedas antiguas.
    pub v: u8,
    /// Nonce en base64. Único por operación de cifrado.
    pub nonce: String,
    /// Ciphertext con el tag de autenticación incluido, en base64.
    pub ct: String,
}

/// Versión actual del formato de item.
const ITEM_VERSION: u8 = 1;

/// Cifra un valor serializable como item de la bóveda.
///
/// `aad` son datos autenticados pero no cifrados: viajan en claro y quedan
/// ligados al ciphertext. Se usa para atar un item a su contexto (por ejemplo
/// el identificador del paquete al que pertenece), de modo que moverlo a otro
/// sitio invalide la autenticación.
pub fn seal<T: Serialize>(key: &VaultKey, value: &T, aad: &[u8]) -> Result<SealedItem> {
    let plaintext =
        serde_json::to_vec(value).map_err(|e| Error::Format(format!("no serializable: {e}")))?;

    let cipher = Aes256Gcm::new(key.as_bytes().into());

    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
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

/// Descifra un item y lo deserializa.
///
/// Falla si la clave es incorrecta, si el ciphertext fue alterado, o si el
/// `aad` no coincide exactamente con el usado al cifrar.
pub fn open<T: for<'de> Deserialize<'de>>(
    key: &VaultKey,
    item: &SealedItem,
    aad: &[u8],
) -> Result<T> {
    if item.v != ITEM_VERSION {
        return Err(Error::Format(format!(
            "versión de item no soportada: {}",
            item.v
        )));
    }

    let nonce_bytes = B64
        .decode(&item.nonce)
        .map_err(|e| Error::Format(format!("nonce ilegible: {e}")))?;
    if nonce_bytes.len() != NONCE_LEN {
        return Err(Error::Format(format!(
            "nonce inválido: {} bytes",
            nonce_bytes.len()
        )));
    }
    let ct = B64
        .decode(&item.ct)
        .map_err(|e| Error::Format(format!("ciphertext ilegible: {e}")))?;

    let cipher = Aes256Gcm::new(key.as_bytes().into());
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, Payload { msg: &ct, aad })
        .map_err(|_| Error::Decryption)?;

    serde_json::from_slice(&plaintext)
        .map_err(|e| Error::Format(format!("contenido inesperado: {e}")))
}
