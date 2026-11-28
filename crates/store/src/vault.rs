//! Vaults as the instance keeps them on disk.
//!
//! What a vault record holds is fixed by ADR 0015: the wrapped data key and
//! its salt, the destruction key's verifier, the current split id, and the
//! metadata the instance needs unattended (name, k, n, heir contacts). The
//! data key, the vault password, the destruction key and the shares are
//! returned once at creation and never written.

use eternia_core::keys::{generate_salt, MasterKey, VaultKey, KEY_LEN, SALT_LEN};
use eternia_core::threshold::{self, Share, SplitParams};
use eternia_core::vault::SealedItem;
use eternia_core::Digest32;
use rand::Rng;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{Error, Result};
use crate::secret::{GeneratedSecret, Verifier};

/// Bytes of a vault id: 128 bits, so an id cannot be guessed. It also serves
/// as the address of the unlock page (ADR 0015).
const ID_BYTES: usize = 16;

/// Format version of a stored vault record.
const RECORD_VERSION: u8 = 1;

/// Associated data label binding a wrapped data key to its vault.
const WRAP_LABEL: &str = "eternia/wrapped-data-key/v1";

/// An heir as the owner described them. Stored in clear: the instance needs
/// these to reach the heirs unattended (ADR 0015).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heir {
    pub name: String,
    pub email: String,
    pub phone: String,
}

/// An heir once the vault exists, carrying the identifier the instance gave
/// them.
///
/// Two people may legitimately share a name, so the name cannot tell them
/// apart. The identifier can, and it is what every later reference to an heir
/// uses: the download filename, the heading on the owner's screen, and the
/// record itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedHeir {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
}

impl RecordedHeir {
    fn of(heir: &Heir) -> Self {
        Self {
            id: random_id(),
            name: heir.name.clone(),
            email: heir.email.clone(),
            phone: heir.phone.clone(),
        }
    }
}

/// The data key of a vault: the secret that is split among the heirs and that
/// seals every document.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct DataKey([u8; KEY_LEN]);

impl DataKey {
    fn generate() -> Self {
        let mut bytes = [0u8; KEY_LEN];
        rand::rng().fill_bytes(&mut bytes);
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    pub(crate) fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }
}

/// Redacted: a data key must not reach a log or a panic message through a
/// derived `Debug`.
impl std::fmt::Debug for DataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataKey(redacted)")
    }
}

/// What the instance stores for one vault.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultRecord {
    pub v: u8,
    pub id: String,
    pub name: String,
    pub threshold: u8,
    pub total: u8,
    pub heirs: Vec<RecordedHeir>,
    /// Argon2id salt for the key derived from the vault password, in hex.
    pub wrap_salt: String,
    /// The data key sealed under that derived key.
    pub wrapped_data_key: SealedItem,
    pub destruction_verifier: Verifier,
    /// The split the heirs' shares belong to, so the unlock page can tell a
    /// current share from a stale one (ADR 0012).
    pub split_id: Digest32,
    pub created: String,
}

/// What the owner sees once, and only once, when a vault is created.
pub struct NewVault {
    pub record: VaultRecord,
    pub password: GeneratedSecret,
    pub destruction_key: GeneratedSecret,
    pub data_key: DataKey,
    pub shares: Vec<Share>,
}

/// The identity of a vault as a listing shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultSummary {
    pub id: String,
    pub name: String,
    pub threshold: u8,
    pub total: u8,
}

impl From<&VaultRecord> for VaultSummary {
    fn from(r: &VaultRecord) -> Self {
        Self {
            id: r.id.clone(),
            name: r.name.clone(),
            threshold: r.threshold,
            total: r.total,
        }
    }
}

/// The parameters the owner supplies to create a vault.
pub struct NewVaultRequest<'a> {
    pub name: &'a str,
    pub threshold: u8,
    pub heirs: &'a [Heir],
    /// Creation date in ISO-8601. Supplied by the caller so this crate is not
    /// tied to a clock.
    pub created: &'a str,
}

pub(crate) fn random_id() -> String {
    let mut bytes = [0u8; ID_BYTES];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Associated data that binds a wrapped data key to the vault it belongs to:
/// a wrapped key copied into another vault's record fails to unwrap.
fn wrap_aad(id: &str) -> Vec<u8> {
    let mut aad = Vec::new();
    for field in [WRAP_LABEL.as_bytes(), id.as_bytes()] {
        aad.extend_from_slice(&(field.len() as u64).to_be_bytes());
        aad.extend_from_slice(field);
    }
    aad
}

fn wrapping_key(password: &str, salt: &[u8]) -> Result<VaultKey> {
    let master = MasterKey::derive(password, salt).map_err(|_| Error::Opaque)?;
    let (_auth, vault_key) = master.split();
    Ok(vault_key)
}

/// Creates a vault: generates its three secrets, splits the data key among the
/// heirs and returns everything the owner has to write down once.
///
/// ADR 0015's `2 <= k <= n <= 255` is enforced by [`threshold::split`], which
/// rejects every case below the threshold, above the heir count, and beyond
/// the 255 that GF(256) allows. Checking it a second time here would be a
/// second rule to keep in step with the first.
pub fn create(request: &NewVaultRequest<'_>) -> Result<NewVault> {
    if request.name.trim().is_empty() {
        return Err(Error::InvalidVault("the name is empty".into()));
    }
    if request
        .heirs
        .iter()
        .any(|heir| heir.email.trim().is_empty())
    {
        return Err(Error::InvalidVault("an heir has no email".into()));
    }

    let id = random_id();
    let password = GeneratedSecret::generate();
    let destruction_key = GeneratedSecret::generate();
    let data_key = DataKey::generate();

    let salt = generate_salt();
    let wrapping = wrapping_key(password.as_str(), &salt)?;
    let wrapped_data_key =
        eternia_core::vault::seal(&wrapping, &data_key.0.to_vec(), &wrap_aad(&id))
            .map_err(|_| Error::Opaque)?;

    let heirs: Vec<RecordedHeir> = request.heirs.iter().map(RecordedHeir::of).collect();

    // The custodian label stays the name the owner wrote: it is what lets a
    // person recognise their own share, and ADR 0012's commitment covers the
    // share material and the participant byte, not this field.
    let names: Vec<String> = heirs.iter().map(|h| h.name.clone()).collect();
    let shares = threshold::split(
        data_key.as_bytes(),
        &SplitParams {
            package: &id,
            custodians: &names,
            threshold: request.threshold,
            created: request.created,
        },
    )
    .map_err(|e| Error::InvalidVault(e.to_string()))?;

    // Taken from the shares rather than from the request: the split is what
    // validated n, so this cast cannot truncate.
    let total = shares.len() as u8;
    let split_id = shares[0].split_id;

    Ok(NewVault {
        record: VaultRecord {
            v: RECORD_VERSION,
            id,
            name: request.name.to_string(),
            threshold: request.threshold,
            total,
            heirs,
            wrap_salt: salt.iter().map(|b| format!("{b:02x}")).collect(),
            wrapped_data_key,
            destruction_verifier: Verifier::of(destruction_key.as_str()),
            split_id,
            created: request.created.to_string(),
        },
        password,
        destruction_key,
        data_key,
        shares,
    })
}

/// Unwraps a vault's data key with its password.
///
/// A wrong password and an altered wrapped key both fail as [`Error::Opaque`]:
/// the AEAD cannot tell them apart and neither does this.
pub fn unwrap_data_key(record: &VaultRecord, password: &str) -> Result<DataKey> {
    let salt = decode_hex(&record.wrap_salt)?;
    if salt.len() != SALT_LEN {
        return Err(Error::Opaque);
    }
    let wrapping = wrapping_key(password, &salt)?;
    let bytes: Vec<u8> =
        eternia_core::vault::open(&wrapping, &record.wrapped_data_key, &wrap_aad(&record.id))
            .map_err(|_| Error::Opaque)?;

    let mut key = [0u8; KEY_LEN];
    if bytes.len() != KEY_LEN {
        return Err(Error::Opaque);
    }
    key.copy_from_slice(&bytes);
    Ok(DataKey::from_bytes(key))
}

fn decode_hex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return Err(Error::Format("odd number of hex characters".into()));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&s[i..i + 2], 16)
                .map_err(|e| Error::Format(format!("not hexadecimal: {e}")))
        })
        .collect()
}
