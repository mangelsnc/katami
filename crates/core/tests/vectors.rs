//! Vectores de prueba de fuentes externas.
//!
//! Los tests de `crypto.rs` comprueban que el núcleo es coherente consigo
//! mismo. Estos comprueban que las primitivas coinciden con la especificación:
//! un sistema puede ser perfectamente autoconsistente y estar mal.

use hkdf::Hkdf;
use sha2::Sha256;

/// RFC 5869, apéndice A.1: caso básico de HKDF-SHA256.
#[test]
fn hkdf_sha256_rfc5869_caso_1() {
    let ikm = hex::decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b").unwrap();
    let salt = hex::decode("000102030405060708090a0b0c").unwrap();
    let info = hex::decode("f0f1f2f3f4f5f6f7f8f9").unwrap();

    let expected = "3cb25f25faacd57a90434f64d0362f2a\
                    2d2d0a90cf1a5a4c5db02d56ecc4c5bf\
                    34007208d5b887185865";

    let hkdf = Hkdf::<Sha256>::new(Some(&salt), &ikm);
    let mut okm = vec![0u8; 42];
    hkdf.expand(&info, &mut okm).unwrap();

    assert_eq!(hex::encode(&okm), expected);
}

/// RFC 5869, apéndice A.3: HKDF-SHA256 con salt e info vacíos.
#[test]
fn hkdf_sha256_rfc5869_caso_3_sin_salt() {
    let ikm = hex::decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b").unwrap();

    let expected = "8da4e775a563c18f715f802a063c5a31\
                    b8a11f5c5ee1879ec3454e5f3c738d2d\
                    9d201395faa4b61a96c8";

    let hkdf = Hkdf::<Sha256>::new(None, &ikm);
    let mut okm = vec![0u8; 42];
    hkdf.expand(&[], &mut okm).unwrap();

    assert_eq!(hex::encode(&okm), expected);
}

/// Vector de Argon2id del RFC 9106, sección 5.3.
///
/// Fija los parámetros del RFC (no los de Eternia) para comprobar que la
/// librería implementa el algoritmo correctamente. Este vector incluye
/// secret y associated data, que Eternia no usa pero el RFC sí.
#[test]
fn argon2id_rfc9106() {
    use argon2::{Algorithm, Argon2, AssociatedData, KeyId, ParamsBuilder, Version};

    let password = [0x01u8; 32];
    let salt = [0x02u8; 16];
    let secret = [0x03u8; 8];
    let ad = [0x04u8; 12];

    let expected = "0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659";

    let params = ParamsBuilder::new()
        .m_cost(32)
        .t_cost(3)
        .p_cost(4)
        .output_len(32)
        .data(AssociatedData::new(&ad).unwrap())
        .keyid(KeyId::new(&secret).unwrap())
        .build()
        .unwrap();

    let argon2 =
        Argon2::new_with_secret(&secret, Algorithm::Argon2id, Version::V0x13, params).unwrap();

    let mut out = [0u8; 32];
    argon2
        .hash_password_into(&password, &salt, &mut out)
        .unwrap();

    assert_eq!(hex::encode(out), expected);
}

/// AES-256-GCM del NIST CAVP: caso con plaintext y AAD vacíos.
#[test]
fn aes_256_gcm_nist_vector() {
    use aes_gcm::aead::Aead;
    use aes_gcm::{Aes256Gcm, KeyInit, Nonce};

    let key =
        hex::decode("b52c505a37d78eda5dd34f20c22540ea1b58963cf8e5bf8ffa85f9f2492505b4").unwrap();
    let nonce = hex::decode("516c33929df5a3284ff463d7").unwrap();
    // Para plaintext vacío, la salida es solo el tag de 16 bytes.
    let expected_tag = "bdc1ac884d332457a1d2664f168c76f0";

    let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
    let out = cipher.encrypt(Nonce::from_slice(&nonce), &[][..]).unwrap();

    assert_eq!(hex::encode(&out), expected_tag);
}
