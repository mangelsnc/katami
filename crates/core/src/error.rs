//! Errores del núcleo.
//!
//! Los errores criptográficos son deliberadamente opacos: no distinguen entre
//! "contraseña incorrecta" y "datos manipulados" en el mensaje, para no dar
//! información útil a quien intenta abrir una bóveda ajena.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// Fallo al derivar la clave desde la contraseña.
    KeyDerivation(String),
    /// El salt no tiene la longitud esperada del formato.
    BadSaltLength { expected: usize, got: usize },
    /// El descifrado falló: contraseña incorrecta o datos manipulados.
    /// No se distingue cuál a propósito.
    Decryption,
    /// El contenido descifrado no tiene el formato esperado.
    Format(String),
    /// El reparto o la reconstrucción no se pudo completar.
    Threshold(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyDerivation(msg) => write!(f, "no se pudo derivar la clave: {msg}"),
            Self::BadSaltLength { expected, got } => {
                write!(f, "salt inválido: se esperaban {expected} bytes, hay {got}")
            }
            Self::Decryption => write!(
                f,
                "no se pudo descifrar: la contraseña es incorrecta o los datos han sido alterados"
            ),
            Self::Format(msg) => write!(f, "formato inválido: {msg}"),
            Self::Threshold(msg) => write!(f, "reparto de umbral: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
