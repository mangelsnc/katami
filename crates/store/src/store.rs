//! A data directory holding one file per vault.

use std::fs;
use std::path::{Path, PathBuf};

use eternia_core::bundle::{Bundle, Document};

use crate::document::{self, DocumentSummary};
use crate::error::{Error, Result};
use crate::vault::{
    self, random_id, DataKey, NewVault, NewVaultRequest, VaultRecord, VaultSummary,
};

/// Subdirectory of the data directory where vault records live.
const VAULTS_DIR: &str = "vaults";

/// Subdirectory holding one sealed document bundle per vault.
const BUNDLES_DIR: &str = "bundles";

/// Vault storage rooted at a directory the caller supplies.
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Opens the data directory, creating it if it is not there yet.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join(VAULTS_DIR))?;
        fs::create_dir_all(root.join(BUNDLES_DIR))?;
        Ok(Self { root })
    }

    fn path_of(&self, id: &str) -> PathBuf {
        self.root.join(VAULTS_DIR).join(format!("{id}.json"))
    }

    fn bundle_path_of(&self, id: &str) -> PathBuf {
        self.root.join(BUNDLES_DIR).join(format!("{id}.json"))
    }

    /// Creates a vault and writes its record.
    ///
    /// The returned [`NewVault`] is the only time the password, the
    /// destruction key, the data key and the shares exist outside memory on
    /// this machine: none of them reaches the record written here.
    pub fn create_vault(&self, request: &NewVaultRequest<'_>) -> Result<NewVault> {
        let new = vault::create(request)?;
        let bundle = Bundle::seal(
            &new.record.id,
            &document::sealing_key(&new.data_key),
            &[],
            &new.shares,
        )
        .map_err(|e| Error::InvalidVault(e.to_string()))?;
        self.write(&new.record)?;
        self.write_bundle(&bundle)?;
        Ok(new)
    }

    fn write(&self, record: &VaultRecord) -> Result<()> {
        let encoded = serde_json::to_vec_pretty(record)
            .map_err(|e| Error::Format(format!("the record is not serializable: {e}")))?;
        fs::write(self.path_of(&record.id), encoded)?;
        Ok(())
    }

    fn write_bundle(&self, bundle: &Bundle) -> Result<()> {
        let encoded = serde_json::to_vec_pretty(bundle)
            .map_err(|e| Error::Format(format!("the bundle is not serializable: {e}")))?;
        fs::write(self.bundle_path_of(&bundle.vault_id), encoded)?;
        Ok(())
    }

    /// The vault's sealed documents, as the unlock page needs them: the
    /// bundle opens with k shares and with nothing else.
    pub fn bundle(&self, id: &str) -> Result<Bundle> {
        let path = self.bundle_path_of(id);
        if !is_vault_id(id) || !path.is_file() {
            return Err(Error::UnknownVault(id.to_string()));
        }
        let bytes = fs::read(path)?;
        serde_json::from_slice(&bytes)
            .map_err(|e| Error::Format(format!("unreadable document bundle: {e}")))
    }

    pub fn record(&self, id: &str) -> Result<VaultRecord> {
        let path = self.path_of(id);
        if !is_vault_id(id) || !path.is_file() {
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
        let mut out: Vec<VaultSummary> = self.records()?.iter().map(VaultSummary::from).collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(out)
    }

    /// Every vault's full record, which activation needs: reaching an heir
    /// takes the contacts, and those are not in a summary.
    pub fn records(&self) -> Result<Vec<VaultRecord>> {
        let mut out = Vec::new();
        for entry in fs::read_dir(self.root.join(VAULTS_DIR))? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let bytes = fs::read(&path)?;
            out.push(
                serde_json::from_slice::<VaultRecord>(&bytes)
                    .map_err(|e| Error::Format(format!("unreadable vault record: {e}")))?,
            );
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    /// Adds a document to a vault, returning the id it was given.
    ///
    /// The password is what produces the data key, so a wrong one adds
    /// nothing. The vault's split is untouched: shares already handed out
    /// recover this document too.
    pub fn add_document(
        &self,
        id: &str,
        password: &str,
        title: &str,
        body: &str,
    ) -> Result<String> {
        let key = self.open_vault(id, password)?;
        self.add_document_with(id, &key, title, body)
    }

    /// Lists a vault's documents. Titles are ciphertext on disk, so this
    /// needs the password as much as reading a body does.
    pub fn list_documents(&self, id: &str, password: &str) -> Result<Vec<DocumentSummary>> {
        let key = self.open_vault(id, password)?;
        self.list_documents_with(id, &key)
    }

    pub fn read_document(&self, id: &str, password: &str, document_id: &str) -> Result<Document> {
        let key = self.open_vault(id, password)?;
        self.read_document_with(id, &key, document_id)
    }

    /// Deletes one document, leaving the rest of the bundle as it was.
    pub fn delete_document(&self, id: &str, password: &str, document_id: &str) -> Result<()> {
        let key = self.open_vault(id, password)?;
        self.delete_document_with(id, &key, document_id)
    }

    /// The `_with` operations take a data key [`Store::open_vault`] already
    /// returned for this same vault, so a key held for a session is used
    /// without the password. They do not check that the key is this vault's:
    /// a key of another vault would seal a document no one can open here.
    pub fn add_document_with(
        &self,
        id: &str,
        key: &DataKey,
        title: &str,
        body: &str,
    ) -> Result<String> {
        let mut bundle = self.bundle(id)?;
        let document = Document {
            id: random_id(),
            title: title.to_string(),
            body: body.to_string(),
        };
        document::put(&mut bundle, key, &document)?;
        self.write_bundle(&bundle)?;
        Ok(document.id)
    }

    pub fn list_documents_with(&self, id: &str, key: &DataKey) -> Result<Vec<DocumentSummary>> {
        document::list(&self.bundle(id)?, key)
    }

    /// An id the bundle does not hold is [`Error::UnknownDocument`]; one that
    /// is there and does not open is [`Error::Opaque`].
    pub fn read_document_with(
        &self,
        id: &str,
        key: &DataKey,
        document_id: &str,
    ) -> Result<Document> {
        let bundle = self.bundle(id)?;
        if !bundle.documents.iter().any(|d| d.id == document_id) {
            return Err(Error::UnknownDocument(document_id.to_string()));
        }
        document::read(&bundle, key, document_id)
    }

    /// Removing a sealed entry needs no key, but asking for one keeps every
    /// document operation behind an opened vault.
    pub fn delete_document_with(&self, id: &str, _key: &DataKey, document_id: &str) -> Result<()> {
        let mut bundle = self.bundle(id)?;
        if !bundle.remove(document_id) {
            return Err(Error::UnknownDocument(document_id.to_string()));
        }
        self.write_bundle(&bundle)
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
        let bundle = self.bundle_path_of(id);
        if bundle.is_file() {
            fs::remove_file(bundle)?;
        }
        Ok(())
    }
}

/// An id reaches this crate from a URL, and it becomes part of a file path:
/// anything but the hex [`random_id`] produces names no vault.
fn is_vault_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit())
}
