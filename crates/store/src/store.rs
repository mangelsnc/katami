//! A data directory holding one file per vault.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::vault::{self, DataKey, NewVault, NewVaultRequest, VaultRecord, VaultSummary};

/// Subdirectory of the data directory where vault records live. Documents
/// will sit beside it, so vaults are not at the root.
const VAULTS_DIR: &str = "vaults";

/// Vault storage rooted at a directory the caller supplies.
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Opens the data directory, creating it if it is not there yet.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join(VAULTS_DIR))?;
        Ok(Self { root })
    }

    fn path_of(&self, id: &str) -> PathBuf {
        self.root.join(VAULTS_DIR).join(format!("{id}.json"))
    }

    /// Creates a vault and writes its record.
    ///
    /// The returned [`NewVault`] is the only time the password, the
    /// destruction key, the data key and the shares exist outside memory on
    /// this machine: none of them reaches the record written here.
    pub fn create_vault(&self, request: &NewVaultRequest<'_>) -> Result<NewVault> {
        let new = vault::create(request)?;
        self.write(&new.record)?;
        Ok(new)
    }

    fn write(&self, record: &VaultRecord) -> Result<()> {
        let encoded = serde_json::to_vec_pretty(record)
            .map_err(|e| Error::Format(format!("the record is not serializable: {e}")))?;
        fs::write(self.path_of(&record.id), encoded)?;
        Ok(())
    }

    pub fn record(&self, id: &str) -> Result<VaultRecord> {
        let path = self.path_of(id);
        if !path.is_file() {
            return Err(Error::UnknownVault(id.to_string()));
        }
        let bytes = fs::read(path)?;
        serde_json::from_slice(&bytes)
            .map_err(|e| Error::Format(format!("unreadable vault record: {e}")))
    }

    /// Unwraps a vault's data key with its password.
    pub fn open_vault(&self, id: &str, password: &str) -> Result<DataKey> {
        let record = self.record(id)?;
        vault::unwrap_data_key(&record, password)
    }

    /// Every vault this directory holds, ordered by name so a listing is
    /// stable between calls.
    pub fn list(&self) -> Result<Vec<VaultSummary>> {
        let mut out = Vec::new();
        for entry in fs::read_dir(self.root.join(VAULTS_DIR))? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let bytes = fs::read(&path)?;
            let record: VaultRecord = serde_json::from_slice(&bytes)
                .map_err(|e| Error::Format(format!("unreadable vault record: {e}")))?;
            out.push(VaultSummary::from(&record));
        }
        out.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(out)
    }

    /// Destroys a vault, which requires its destruction key.
    ///
    /// A lost destruction key is unrecoverable and then the vault cannot be
    /// destroyed through the application: that is ADR 0015's decision, not an
    /// omission.
    pub fn destroy_vault(&self, id: &str, destruction_key: &str) -> Result<()> {
        let record = self.record(id)?;
        if !record.destruction_verifier.matches(destruction_key) {
            return Err(Error::WrongDestructionKey);
        }
        fs::remove_file(self.path_of(id))?;
        Ok(())
    }
}
