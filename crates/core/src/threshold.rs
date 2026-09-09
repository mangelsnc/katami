//! Reparto de un secreto entre custodios con umbral k-de-n.
//!
//! El algoritmo lo aporta `vsss-rs` sobre GF(256) (ADR 0009): aquí no se
//! implementa aritmética de cuerpos finitos. Lo que añade este módulo son los
//! metadatos que hacen usable un fragmento años después de generarlo — quién
//! lo custodia, de qué paquete es, cuántos hacen falta — y su serialización
//! para poder distribuirlo.

use serde::{Deserialize, Serialize};
use vsss_rs::Gf256;
use zeroize::Zeroize;

use crate::error::{Error, Result};

/// Máximo de custodios. Lo impone GF(256): los identificadores de participante
/// son un byte y el 0 está reservado.
pub const MAX_CUSTODIANS: u8 = 255;

/// Versión del formato de fragmento, para poder migrar sin invalidar los
/// fragmentos que ya están en manos de los custodios.
const SHARE_VERSION: u8 = 1;

/// Un fragmento tal y como se entrega a un custodio.
///
/// Los metadatos viajan en claro a propósito: un custodio tiene que poder leer
/// de qué va su fragmento sin reunir al grupo. No revelan nada del secreto.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Share {
    /// Versión del formato.
    pub v: u8,
    /// Identificador del paquete al que pertenece el secreto repartido.
    pub package: String,
    /// Nombre del custodio, tal y como lo escribió el titular. Sirve para que
    /// una persona reconozca su propio fragmento, no como identidad
    /// criptográfica.
    pub custodian: String,
    /// Cuántos fragmentos hacen falta para reconstruir.
    pub threshold: u8,
    /// Cuántos se repartieron en total.
    pub total: u8,
    /// Fecha de generación en formato ISO-8601. Contexto para el custodio:
    /// permite saber si su fragmento corresponde al reparto vigente.
    pub created: String,
    /// El fragmento en sí, en base64. Incluye el identificador de participante.
    pub data: String,
}

/// Parámetros de un reparto.
#[derive(Debug, Clone)]
pub struct SplitParams<'a> {
    /// Identificador del paquete.
    pub package: &'a str,
    /// Nombres de los custodios. Su número determina `n`.
    pub custodians: &'a [String],
    /// Cuántos fragmentos hacen falta para reconstruir.
    pub threshold: u8,
    /// Fecha de generación, en ISO-8601. La aporta quien llama para no atar
    /// este módulo a un reloj y poder fijarla en los tests.
    pub created: &'a str,
}

/// Reparte un secreto entre los custodios indicados.
///
/// Devuelve un fragmento por custodio, en el mismo orden.
pub fn split(secret: &[u8], params: &SplitParams<'_>) -> Result<Vec<Share>> {
    let total = params.custodians.len();

    if secret.is_empty() {
        return Err(Error::Threshold("el secreto está vacío".into()));
    }
    if total < 2 {
        return Err(Error::Threshold(
            "hacen falta al menos 2 custodios para que repartir tenga sentido".into(),
        ));
    }
    if total > MAX_CUSTODIANS as usize {
        return Err(Error::Threshold(format!(
            "máximo {MAX_CUSTODIANS} custodios, se han indicado {total}"
        )));
    }
    if params.threshold < 2 {
        return Err(Error::Threshold(
            "un umbral de 1 no reparte nada: cualquier fragmento abriría el secreto".into(),
        ));
    }
    if params.threshold as usize > total {
        return Err(Error::Threshold(format!(
            "umbral {} mayor que el número de custodios ({total}): sería irrecuperable",
            params.threshold
        )));
    }

    let raw = Gf256::split_bytes(params.threshold as usize, total, secret, rand::rng())
        .map_err(|e| Error::Threshold(format!("no se pudo repartir: {e}")))?;

    Ok(raw
        .into_iter()
        .zip(params.custodians)
        .map(|(data, custodian)| Share {
            v: SHARE_VERSION,
            package: params.package.to_string(),
            custodian: custodian.clone(),
            threshold: params.threshold,
            total: total as u8,
            created: params.created.to_string(),
            data: encode(&data),
        })
        .collect())
}

/// Reconstruye el secreto a partir de un grupo de fragmentos.
///
/// Falla si no llegan al umbral, si mezclan paquetes distintos, o si el
/// material no es coherente.
pub fn combine(shares: &[Share]) -> Result<Vec<u8>> {
    let first = shares
        .first()
        .ok_or_else(|| Error::Threshold("no se ha aportado ningún fragmento".into()))?;

    // Mezclar paquetes daría un resultado silenciosamente incorrecto: es mejor
    // rechazarlo que devolver basura que parece un secreto.
    if let Some(other) = shares.iter().find(|s| s.package != first.package) {
        return Err(Error::Threshold(format!(
            "los fragmentos son de paquetes distintos: '{}' y '{}'",
            first.package, other.package
        )));
    }
    if let Some(other) = shares.iter().find(|s| s.threshold != first.threshold) {
        return Err(Error::Threshold(format!(
            "los fragmentos declaran umbrales distintos: {} y {}",
            first.threshold, other.threshold
        )));
    }
    if shares.iter().any(|s| s.v != SHARE_VERSION) {
        return Err(Error::Threshold(
            "hay fragmentos de una versión de formato no soportada".into(),
        ));
    }

    if shares.len() < first.threshold as usize {
        return Err(Error::Threshold(format!(
            "hacen falta {} fragmentos y solo hay {}",
            first.threshold,
            shares.len()
        )));
    }

    let mut decoded = Vec::with_capacity(shares.len());
    for s in shares {
        decoded.push(decode(&s.data)?);
    }

    // Dos fragmentos del mismo custodio no aportan información nueva y la
    // interpolación falla de forma poco clara: se detecta aquí.
    let mut ids: Vec<u8> = decoded.iter().filter_map(|d| d.first().copied()).collect();
    ids.sort_unstable();
    let unique = ids.len();
    ids.dedup();
    if ids.len() != unique {
        return Err(Error::Threshold(
            "hay fragmentos repetidos: cada uno debe venir de un custodio distinto".into(),
        ));
    }

    let secret = Gf256::combine_bytes(&decoded[..])
        .map_err(|e| Error::Threshold(format!("no se pudo reconstruir: {e}")))?;

    decoded.iter_mut().for_each(|d| d.zeroize());

    Ok(secret)
}

fn encode(bytes: &[u8]) -> String {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    B64.encode(bytes)
}

fn decode(s: &str) -> Result<Vec<u8>> {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    B64.decode(s)
        .map_err(|e| Error::Threshold(format!("fragmento ilegible: {e}")))
}
