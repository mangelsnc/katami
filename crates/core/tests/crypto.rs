//! Tests del núcleo criptográfico.
//!
//! Los cuatro primeros replican las comprobaciones que hacía el
//! `crypto_demo.py` original de Eternia, para no perder garantías al portar.

use eternia_core::{generate_salt, open, seal, MasterKey, SealedItem, SALT_LEN};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Credential {
    title: String,
    seed_phrase: String,
}

fn sample() -> Credential {
    Credential {
        title: "Bitcoin Wallet (Ledger)".into(),
        seed_phrase: "abandon ability able about above absent".into(),
    }
}

const AAD: &[u8] = b"paquete:conyuge";

// ── Comprobaciones heredadas del demo original ──────────────────────────────

#[test]
fn misma_password_y_salt_producen_la_misma_clave() {
    let salt = generate_salt();
    let a = MasterKey::derive("MiContraseñaSegura2026!", &salt).unwrap();
    let b = MasterKey::derive("MiContraseñaSegura2026!", &salt).unwrap();
    assert_eq!(a.as_bytes(), b.as_bytes());
}

#[test]
fn distinto_salt_produce_distinta_clave() {
    let a = MasterKey::derive("misma password", &generate_salt()).unwrap();
    let b = MasterKey::derive("misma password", &generate_salt()).unwrap();
    assert_ne!(
        a.as_bytes(),
        b.as_bytes(),
        "el salt debe hacer única cada bóveda"
    );
}

#[test]
fn ciclo_completo_cifrar_descifrar() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let sealed = seal(&vault_key, &sample(), AAD).unwrap();
    let recovered: Credential = open(&vault_key, &sealed, AAD).unwrap();

    assert_eq!(recovered, sample());
}

#[test]
fn ciphertext_manipulado_es_rechazado() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();
    let sealed = seal(&vault_key, &sample(), AAD).unwrap();

    // Invertir un byte del ciphertext, como hacía el demo.
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    let mut raw = B64.decode(&sealed.ct).unwrap();
    raw[0] ^= 0xFF;

    let tampered = SealedItem {
        ct: B64.encode(&raw),
        ..sealed
    };

    let result: Result<Credential, _> = open(&vault_key, &tampered, AAD);
    assert!(result.is_err(), "GCM debe detectar la manipulación");
}

#[test]
fn clave_incorrecta_no_descifra() {
    let salt = generate_salt();
    let (_, good) = MasterKey::derive("la buena", &salt).unwrap().split();
    let (_, bad) = MasterKey::derive("la mala", &salt).unwrap().split();

    let sealed = seal(&good, &sample(), AAD).unwrap();

    let result: Result<Credential, _> = open(&bad, &sealed, AAD);
    assert!(result.is_err(), "sin la clave correcta es irrecuperable");
}

// ── Garantías nuevas, no cubiertas por el demo ──────────────────────────────

#[test]
fn hkdf_separa_las_subclaves() {
    let salt = generate_salt();
    let (auth, vault) = MasterKey::derive("pw", &salt).unwrap().split();
    assert_ne!(
        auth.as_bytes(),
        vault.as_bytes(),
        "auth y vault deben ser independientes"
    );
}

#[test]
fn el_aad_liga_el_item_a_su_contexto() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let sealed = seal(&vault_key, &sample(), b"paquete:conyuge").unwrap();

    // Mover el item a otro paquete debe invalidar la autenticación.
    let result: Result<Credential, _> = open(&vault_key, &sealed, b"paquete:hijo");
    assert!(
        result.is_err(),
        "un item no debe poder reubicarse en otro paquete"
    );
}

#[test]
fn cada_cifrado_usa_un_nonce_distinto() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let a = seal(&vault_key, &sample(), AAD).unwrap();
    let b = seal(&vault_key, &sample(), AAD).unwrap();

    assert_ne!(a.nonce, b.nonce, "reutilizar nonce en GCM es catastrófico");
    assert_ne!(
        a.ct, b.ct,
        "el mismo contenido no debe dar el mismo cifrado"
    );
}

#[test]
fn salt_de_longitud_incorrecta_es_rechazado() {
    assert!(MasterKey::derive("pw", &[0u8; 8]).is_err());
    assert!(MasterKey::derive("pw", &[0u8; SALT_LEN]).is_ok());
}

#[test]
fn el_verificador_detecta_password_incorrecta() {
    let salt = generate_salt();
    let (good, _) = MasterKey::derive("correcta", &salt).unwrap().split();
    let (bad, _) = MasterKey::derive("incorrecta", &salt).unwrap().split();

    assert_ne!(good.verifier(), bad.verifier());
    // Y es estable para la misma entrada.
    let (again, _) = MasterKey::derive("correcta", &salt).unwrap().split();
    assert_eq!(good.verifier(), again.verifier());
}

#[test]
fn el_item_sobrevive_a_una_ida_y_vuelta_por_json() {
    let salt = generate_salt();
    let (_, vault_key) = MasterKey::derive("pw", &salt).unwrap().split();

    let sealed = seal(&vault_key, &sample(), AAD).unwrap();
    let on_disk = serde_json::to_string(&sealed).unwrap();
    let loaded: SealedItem = serde_json::from_str(&on_disk).unwrap();

    let recovered: Credential = open(&vault_key, &loaded, AAD).unwrap();
    assert_eq!(recovered, sample());
}
