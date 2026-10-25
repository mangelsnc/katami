//! The instance's configuration file: one login, one data directory, one
//! public address (ADR 0018).
//!
//! The owner's password is held here in clear, and hashing it would buy
//! nothing: the same file will carry the provider credentials the instance
//! replays unattended (ADR 0016), which have to stay usable, so whoever reads
//! the file already holds the instance. What the clear password does cost is
//! leakage, and that is where the hardening goes: it never renders through
//! `Debug`, it is zeroized on drop, and it is compared in constant time.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::pipeline::{PipelineConfig, PipelineError};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct OwnerPassword(String);

impl OwnerPassword {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for OwnerPassword {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl<'de> Deserialize<'de> for OwnerPassword {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(d).map(Self)
    }
}

/// Never renders the password, so no accidental `{:?}` puts it in a log.
impl std::fmt::Debug for OwnerPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OwnerPassword(<hidden>)")
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    pub owner_username: String,
    pub owner_password: OwnerPassword,
    pub data_directory: PathBuf,
    pub public_base_url: String,
    pub language: Language,
    #[serde(default)]
    pub pipeline: Option<PipelineConfig>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    Unreadable(String),
    Malformed(String),
    Empty(&'static str),
    Pipeline(PipelineError),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(path) => write!(f, "the configuration file {path} cannot be read"),
            Self::Malformed(detail) => write!(f, "the configuration file is not valid: {detail}"),
            Self::Empty(field) => write!(f, "the configuration field {field} is empty"),
            Self::Pipeline(error) => write!(f, "the check-in pipeline is not usable: {error}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn load(path: &Path) -> std::result::Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path)
            .map_err(|_| ConfigError::Unreadable(path.display().to_string()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> std::result::Result<Self, ConfigError> {
        let config: Self =
            toml::from_str(text).map_err(|e| ConfigError::Malformed(e.message().to_string()))?;
        config.reject_empty_fields()?;
        if let Some(pipeline) = &config.pipeline {
            pipeline.validate().map_err(ConfigError::Pipeline)?;
        }
        Ok(config)
    }

    /// An empty string satisfies TOML but not a login: a blank password would
    /// otherwise let anyone in.
    fn reject_empty_fields(&self) -> std::result::Result<(), ConfigError> {
        for (value, field) in [
            (self.owner_username.as_str(), "ownerUsername"),
            (self.owner_password.as_str(), "ownerPassword"),
            (self.public_base_url.as_str(), "publicBaseUrl"),
        ] {
            if value.is_empty() {
                return Err(ConfigError::Empty(field));
            }
        }
        if self.data_directory.as_os_str().is_empty() {
            return Err(ConfigError::Empty("dataDirectory"));
        }
        Ok(())
    }

    /// Whether the session cookie may carry `Secure`. A browser drops a
    /// `Secure` cookie served over plain http, which would lock the owner out
    /// of an instance reached at a local address before a proxy is in front.
    pub fn serves_https(&self) -> bool {
        self.public_base_url.starts_with("https://")
    }
}
