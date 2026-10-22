//! A vault's documents, sealed under one random data key.
//!
//! The data key is never derived from a password: it is 32 bytes from the
//! operating system's CSPRNG, split among the heirs with [`crate::threshold`]
//! so that k of them reconstruct it (ADR 0015). What the instance stores is a
//! [`Bundle`]: the ciphertexts and the metadata needed to recognise the split
//! they belong to, and nothing that opens them.
//!
//! No cryptography is implemented here (ADR 0004): sealing is
//! [`crate::vault`], splitting is [`crate::threshold`], and the associated
//! data uses the length-prefixed framing of [`crate::integrity`].

use rand::Rng;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{Error, Result};
use crate::integrity::Digest32;
use crate::keys::{VaultKey, KEY_LEN};
use crate::threshold::{self, Share};
use crate::vault::{self, SealedItem};

/// Domain label of the associated data that binds a sealed document to its
/// vault and its identity within it.
const DOCUMENT_DOMAIN: &[u8] = b"eternia/vault-document/v1";

const BUNDLE_VERSION: u8 = 1;

/// The key every document of one vault is sealed under. Wiped on drop.
///
/// It is the secret the heirs' shares reconstruct, so it is what
/// [`crate::threshold::combine`] returns at unlock: no further derivation
/// stands between the shares and the documents.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct DataKey([u8; KEY_LEN]);

impl DataKey {
    /// Draws a fresh data key from the operating system's CSPRNG.
    pub fn generate() -> Self {
        let mut bytes = [0u8; KEY_LEN];
        rand::rng().fill_bytes(&mut bytes);
        Self(bytes)
    }

    /// Rebuilds the key from the bytes a reconstruction produced.
    ///
    /// Rejects any other length: a short secret would silently seal under a
    /// key that is not the one that was split.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let exact: [u8; KEY_LEN] = bytes
            .try_into()
            .map_err(|_| Error::Format(format!("a data key is {KEY_LEN} bytes")))?;
        Ok(Self(exact))
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    fn sealing_key(&self) -> VaultKey {
        VaultKey::from_bytes(self.0)
    }
}

impl std::fmt::Debug for DataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataKey(redacted)")
    }
}

/// A document as the owner writes it and as an heir reads it back.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Document {
    /// Identifier within the vault. It travels in the clear, bound to the
    /// ciphertext through the associated data.
    pub id: String,
    pub title: String,
    pub body: String,
}

/// A document of the vault, sealed. The title is sealed with the body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SealedDocument {
    pub id: String,
    pub sealed: SealedItem,
}

/// What the instance stores for one vault's contents.
///
/// It holds no key: the data key is reconstructed from k shares at unlock.
/// `split_id` and `heirs` describe the split those shares must belong to; they
/// reveal nothing about the documents.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bundle {
    /// Format version, so stored vaults can be migrated instead of broken.
    pub v: u8,
    pub vault_id: String,
    /// Identifier of the split whose shares reconstruct this vault's data key.
    pub split_id: Digest32,
    /// How many shares were handed out.
    pub heirs: u8,
    pub documents: Vec<SealedDocument>,
}

impl Bundle {
    /// Seals every document under the data key and records the split its
    /// shares belong to.
    ///
    /// `shares` are the shares of `key` produced for this vault; they are read
    /// only for their `split_id` and their count, and none of them is stored.
    pub fn seal(
        vault_id: &str,
        key: &DataKey,
        documents: &[Document],
        shares: &[Share],
    ) -> Result<Self> {
        let first = shares
            .first()
            .ok_or_else(|| Error::Threshold("a vault needs the shares of its data key".into()))?;
        if shares.iter().any(|s| s.split_id != first.split_id) {
            return Err(Error::Threshold(
                "the shares belong to different splits".into(),
            ));
        }
        if shares.iter().any(|s| s.package != vault_id) {
            return Err(Error::Threshold(
                "the shares were not split for this vault".into(),
            ));
        }

        let mut ids: Vec<&str> = documents.iter().map(|d| d.id.as_str()).collect();
        ids.sort_unstable();
        let total = ids.len();
        ids.dedup();
        if ids.len() != total {
            return Err(Error::Format(
                "two documents share an identifier: the binding would not tell them apart".into(),
            ));
        }

        let sealing = key.sealing_key();
        let documents = documents
            .iter()
            .map(|document| {
                let aad = associated_data(vault_id, &document.id);
                Ok(SealedDocument {
                    id: document.id.clone(),
                    sealed: vault::seal(&sealing, document, &aad)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            v: BUNDLE_VERSION,
            vault_id: vault_id.to_string(),
            split_id: first.split_id,
            heirs: shares.len() as u8,
            documents,
        })
    }

    /// Adds a document, or replaces the one already holding that id.
    ///
    /// Takes the data key directly because the owner reaches it through the
    /// vault password, not through the heirs' shares (ADR 0015). The split
    /// the bundle records is untouched, so shares already in heirs' hands
    /// still recover what is added here.
    pub fn put(&mut self, key: &DataKey, document: &Document) -> Result<()> {
        let aad = associated_data(&self.vault_id, &document.id);
        let sealed = SealedDocument {
            id: document.id.clone(),
            sealed: vault::seal(&key.sealing_key(), document, &aad)?,
        };
        match self.documents.iter_mut().find(|d| d.id == document.id) {
            Some(existing) => *existing = sealed,
            None => self.documents.push(sealed),
        }
        Ok(())
    }

    /// Opens one document with the data key.
    ///
    /// Fails with [`Error::Decryption`] for an unknown id as well as for a
    /// wrong key or altered ciphertext: whether an id exists is not told
    /// apart from whether it opens.
    pub fn open_one(&self, key: &DataKey, document_id: &str) -> Result<Document> {
        let sealed = self
            .documents
            .iter()
            .find(|d| d.id == document_id)
            .ok_or(Error::Decryption)?;
        let aad = associated_data(&self.vault_id, document_id);
        vault::open(&key.sealing_key(), &sealed.sealed, &aad).map_err(|_| Error::Decryption)
    }

    /// Opens every document with the data key, in stored order.
    pub fn open_all(&self, key: &DataKey) -> Result<Vec<Document>> {
        self.documents
            .iter()
            .map(|d| self.open_one(key, &d.id))
            .collect()
    }

    /// Removes a document. Returns whether one was there to remove.
    pub fn remove(&mut self, document_id: &str) -> bool {
        let before = self.documents.len();
        self.documents.retain(|d| d.id != document_id);
        self.documents.len() != before
    }

    /// Reconstructs the data key from the shares and opens every document.
    ///
    /// Fails with [`Error::Decryption`] whatever went wrong — too few shares,
    /// shares of another vault, altered ciphertext. Distinguishing them would
    /// tell whoever is probing which part of their attempt was right.
    pub fn recover(&self, shares: &[Share]) -> Result<Vec<Document>> {
        self.try_recover(shares).map_err(|_| Error::Decryption)
    }

    fn try_recover(&self, shares: &[Share]) -> Result<Vec<Document>> {
        if self.v != BUNDLE_VERSION {
            return Err(Error::Format(format!(
                "unsupported bundle version: {}",
                self.v
            )));
        }
        if shares.iter().any(|s| s.split_id != self.split_id) {
            return Err(Error::Threshold(
                "a share does not belong to this vault's split".into(),
            ));
        }

        let key = DataKey::from_bytes(&threshold::combine(shares)?)?;
        let sealing = key.sealing_key();

        self.documents
            .iter()
            .map(|document| {
                let aad = associated_data(&self.vault_id, &document.id);
                vault::open(&sealing, &document.sealed, &aad)
            })
            .collect()
    }
}

/// Associated data binding a document to its vault and to its identity in it.
///
/// Length prefixes are what make the encoding unambiguous: concatenated plain,
/// `("a", "12")` and `("a1", "2")` would produce the same bytes, and two
/// documents could be swapped without breaking authentication.
fn associated_data(vault_id: &str, document_id: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for field in [DOCUMENT_DOMAIN, vault_id.as_bytes(), document_id.as_bytes()] {
        out.extend_from_slice(&(field.len() as u64).to_be_bytes());
        out.extend_from_slice(field);
    }
    out
}
