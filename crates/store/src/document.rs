//! The documents of a vault, as the instance keeps them.
//!
//! A vault's documents live in one [`Bundle`] file beside its record. The
//! bundle holds only ciphertext: titles are sealed with bodies, and the
//! document id is the single field in the clear (ADR 0015). Every operation
//! here needs the data key, which only the vault password or k shares
//! produce.

use eternia_core::bundle::{Bundle, DataKey as BundleKey, Document};

use crate::error::{Error, Result};
use crate::vault::DataKey;

/// A document as a listing shows it: enough to pick one, nothing more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSummary {
    pub id: String,
    pub title: String,
}

pub(crate) fn sealing_key(key: &DataKey) -> BundleKey {
    BundleKey::from_bytes(key.as_bytes()).expect("a vault data key is already of the key length")
}

pub(crate) fn put(bundle: &mut Bundle, key: &DataKey, document: &Document) -> Result<()> {
    bundle
        .put(&sealing_key(key), document)
        .map_err(|_| Error::Opaque)
}

pub(crate) fn read(bundle: &Bundle, key: &DataKey, document_id: &str) -> Result<Document> {
    bundle
        .open_one(&sealing_key(key), document_id)
        .map_err(|_| Error::Opaque)
}

/// Lists the documents, sorted by title so a listing is stable between calls.
///
/// Every document is opened: the title is ciphertext, so there is no cheaper
/// listing that does not also leak it to disk.
pub(crate) fn list(bundle: &Bundle, key: &DataKey) -> Result<Vec<DocumentSummary>> {
    let mut out: Vec<DocumentSummary> = bundle
        .open_all(&sealing_key(key))
        .map_err(|_| Error::Opaque)?
        .into_iter()
        .map(|d| DocumentSummary {
            id: d.id,
            title: d.title,
        })
        .collect();
    out.sort_by(|a, b| a.title.cmp(&b.title).then(a.id.cmp(&b.id)));
    Ok(out)
}
