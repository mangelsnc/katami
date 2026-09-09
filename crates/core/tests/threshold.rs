//! Tests del reparto de umbral.
//!
//! Comprueban las propiedades del esquema, no la librería: que cualquier grupo
//! de k reconstruye, que k-1 no revela nada, y que un fragmento sobrevive al
//! viaje hasta el custodio y de vuelta.

use eternia_core::{combine, split, Share, SplitParams};

const CREATED: &str = "2026-09-09T12:00:00Z";

fn custodians(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

fn params<'a>(package: &'a str, custodians: &'a [String], threshold: u8) -> SplitParams<'a> {
    SplitParams {
        package,
        custodians,
        threshold,
        created: CREATED,
    }
}

/// Clave simétrica: el caso de uso real.
fn secret() -> Vec<u8> {
    (0u8..32).collect()
}

// ── El DoD ──────────────────────────────────────────────────────────────────

#[test]
fn cualquier_combinacion_de_k_reconstruye() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("herencia", &people, 3)).unwrap();
    assert_eq!(shares.len(), 5);

    // Las diez combinaciones de 3 entre 5, todas deben reconstruir.
    let mut probadas = 0;
    for i in 0..5 {
        for j in (i + 1)..5 {
            for k in (j + 1)..5 {
                let grupo = vec![shares[i].clone(), shares[j].clone(), shares[k].clone()];
                let recovered = combine(&grupo).unwrap_or_else(|e| {
                    panic!("el grupo {i},{j},{k} debería reconstruir, y falló: {e}")
                });
                assert_eq!(recovered, secret(), "grupo {i},{j},{k}");
                probadas += 1;
            }
        }
    }
    assert_eq!(probadas, 10, "deberían probarse las 10 combinaciones");
}

#[test]
fn mas_de_k_tambien_reconstruye() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego"]);
    let shares = split(&secret(), &params("herencia", &people, 2)).unwrap();

    assert_eq!(combine(&shares).unwrap(), secret());
}

#[test]
fn k_menos_uno_no_revela_nada() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("herencia", &people, 3)).unwrap();

    // Con 2 de un umbral de 3: debe rechazarse, no devolver algo plausible.
    for i in 0..5 {
        for j in (i + 1)..5 {
            let grupo = vec![shares[i].clone(), shares[j].clone()];
            match combine(&grupo) {
                Err(_) => {}
                Ok(v) => panic!("el grupo {i},{j} tiene k-1 fragmentos y ha devuelto algo: {v:?}"),
            }
        }
    }
}

#[test]
fn un_solo_fragmento_no_revela_el_secreto() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("herencia", &people, 2)).unwrap();

    for s in &shares {
        assert!(combine(std::slice::from_ref(s)).is_err());
        // Y el material del fragmento no contiene el secreto en claro.
        use base64::engine::general_purpose::STANDARD as B64;
        use base64::Engine;
        let raw = B64.decode(&s.data).unwrap();
        assert!(
            !raw.windows(secret().len())
                .any(|w| w == secret().as_slice()),
            "el fragmento de {} contiene el secreto en claro",
            s.custodian
        );
    }
}

#[test]
fn el_fragmento_sobrevive_a_la_serializacion() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("herencia", &people, 2)).unwrap();

    // Ida y vuelta por JSON, que es como llegará al custodio.
    let viajados: Vec<Share> = shares
        .iter()
        .map(|s| serde_json::from_str(&serde_json::to_string(s).unwrap()).unwrap())
        .collect();

    assert_eq!(viajados, shares);
    assert_eq!(combine(&viajados[..2]).unwrap(), secret());
}

// ── Metadatos ───────────────────────────────────────────────────────────────

#[test]
fn cada_fragmento_lleva_sus_metadatos() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("cartera-btc", &people, 2)).unwrap();

    for (s, nombre) in shares.iter().zip(&people) {
        assert_eq!(s.custodian, *nombre);
        assert_eq!(s.package, "cartera-btc");
        assert_eq!(s.threshold, 2);
        assert_eq!(s.total, 3);
        assert_eq!(s.created, CREATED);
        assert_eq!(s.v, 1);
    }
}

#[test]
fn los_fragmentos_son_distintos_entre_si() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("herencia", &people, 2)).unwrap();

    for i in 0..shares.len() {
        for j in (i + 1)..shares.len() {
            assert_ne!(shares[i].data, shares[j].data);
        }
    }
}

#[test]
fn dos_repartos_del_mismo_secreto_dan_fragmentos_distintos() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let a = split(&secret(), &params("herencia", &people, 2)).unwrap();
    let b = split(&secret(), &params("herencia", &people, 2)).unwrap();

    assert_ne!(
        a[0].data, b[0].data,
        "el reparto debe usar aleatoriedad fresca"
    );
    // Pero ambos reconstruyen el mismo secreto.
    assert_eq!(combine(&a[..2]).unwrap(), combine(&b[..2]).unwrap());
}

// ── Errores que protegen al usuario ─────────────────────────────────────────

#[test]
fn no_se_mezclan_paquetes_distintos() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let a = split(&secret(), &params("cartera", &people, 2)).unwrap();
    let b = split(&secret(), &params("documentos", &people, 2)).unwrap();

    let mezcla = vec![a[0].clone(), b[1].clone()];
    let err = combine(&mezcla).unwrap_err().to_string();
    assert!(
        err.contains("paquetes distintos"),
        "mensaje poco claro: {err}"
    );
}

#[test]
fn no_se_aceptan_fragmentos_repetidos() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("herencia", &people, 2)).unwrap();

    // El mismo fragmento dos veces no son dos custodios.
    let repetido = vec![shares[0].clone(), shares[0].clone()];
    let err = combine(&repetido).unwrap_err().to_string();
    assert!(err.contains("repetidos"), "mensaje poco claro: {err}");
}

#[test]
fn umbral_de_uno_se_rechaza() {
    let people = custodians(&["Ana", "Bruno"]);
    let err = split(&secret(), &params("herencia", &people, 1))
        .unwrap_err()
        .to_string();
    assert!(err.contains("umbral de 1"), "mensaje poco claro: {err}");
}

#[test]
fn umbral_mayor_que_custodios_se_rechaza() {
    let people = custodians(&["Ana", "Bruno"]);
    let err = split(&secret(), &params("herencia", &people, 3))
        .unwrap_err()
        .to_string();
    assert!(err.contains("irrecuperable"), "mensaje poco claro: {err}");
}

#[test]
fn un_solo_custodio_se_rechaza() {
    let people = custodians(&["Ana"]);
    assert!(split(&secret(), &params("herencia", &people, 2)).is_err());
}

#[test]
fn secreto_vacio_se_rechaza() {
    let people = custodians(&["Ana", "Bruno"]);
    assert!(split(&[], &params("herencia", &people, 2)).is_err());
}

#[test]
fn sin_fragmentos_no_se_reconstruye() {
    assert!(combine(&[]).is_err());
}

#[test]
fn fragmento_alterado_no_devuelve_el_secreto() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let mut shares = split(&secret(), &params("herencia", &people, 2)).unwrap();

    // Alterar el material de un fragmento. Shamir no autentica, así que esto
    // no se detecta: devuelve un secreto incorrecto. Es exactamente el motivo
    // por el que hace falta VSS (T-004).
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    let mut raw = B64.decode(&shares[0].data).unwrap();
    raw[3] ^= 0xFF;
    shares[0].data = B64.encode(&raw);

    let recovered = combine(&shares[..2]).unwrap();
    assert_ne!(
        recovered,
        secret(),
        "un fragmento alterado no puede dar el secreto correcto"
    );
}

// ── Casos límite ────────────────────────────────────────────────────────────

#[test]
fn funciona_con_secretos_de_distintos_tamanos() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    for len in [1usize, 16, 32, 64, 1024] {
        let s: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        let shares = split(&s, &params("herencia", &people, 2)).unwrap();
        assert_eq!(combine(&shares[..2]).unwrap(), s, "tamaño {len}");
    }
}

#[test]
fn funciona_con_umbral_igual_al_total() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("herencia", &people, 3)).unwrap();

    assert_eq!(combine(&shares).unwrap(), secret());
    assert!(combine(&shares[..2]).is_err());
}

#[test]
fn funciona_con_muchos_custodios() {
    let people: Vec<String> = (1..=20).map(|i| format!("Custodio {i}")).collect();
    let shares = split(&secret(), &params("herencia", &people, 12)).unwrap();

    assert_eq!(shares.len(), 20);
    assert_eq!(combine(&shares[..12]).unwrap(), secret());
    assert!(combine(&shares[..11]).is_err());
}

/// El test `k_menos_uno_no_revela_nada` pasa porque `combine` valida el umbral
/// antes de interpolar. Eso es una buena defensa, pero no demuestra la
/// propiedad criptográfica. Este test la comprueba de verdad: falsifica los
/// metadatos para colar k-1 fragmentos por la validación y confirma que la
/// interpolación tampoco recupera el secreto.
#[test]
fn k_menos_uno_no_revela_nada_ni_saltandose_la_validacion() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("herencia", &people, 3)).unwrap();

    // Mentir sobre el umbral: decir que bastan 2 cuando el reparto usó 3.
    let mut colados: Vec<Share> = shares[..2].to_vec();
    for s in &mut colados {
        s.threshold = 2;
    }

    match combine(&colados) {
        Err(_) => {}
        Ok(v) => assert_ne!(
            v,
            secret(),
            "con k-1 fragmentos la interpolación no puede dar el secreto"
        ),
    }
}
