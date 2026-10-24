//! The owner's vault endpoints: list and create (ADR 0015).
//!
//! Creation is the only moment the vault password, the destruction key and
//! the shares exist outside the owner's hands. They are in the body of that
//! one response and nowhere else: the store writes none of them, and the
//! listing is built from `VaultSummary`, which cannot carry them.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use eternia_core::threshold::Share;
use eternia_store::{Error as StoreError, Heir, NewVaultRequest};
use serde::{Deserialize, Serialize};

use crate::router::{session_token, Instance};

#[derive(Deserialize)]
pub struct CreateVault {
    pub name: String,
    pub threshold: u8,
    pub heirs: Vec<HeirInput>,
}

#[derive(Deserialize)]
pub struct HeirInput {
    pub name: String,
    pub email: String,
    pub phone: String,
}

#[derive(Serialize)]
pub struct VaultView {
    pub id: String,
    pub name: String,
    pub threshold: u8,
    pub total: u8,
}

/// The one response that carries the secrets. Everything in it is shown to the
/// owner once; nothing in it can be asked for again.
#[derive(Serialize)]
pub struct CreatedVault {
    pub vault: VaultView,
    pub password: String,
    pub destruction_key: String,
    pub shares: Vec<HeirShare>,
}

#[derive(Serialize)]
pub struct HeirShare {
    pub heir: String,
    /// The identifier the instance gave this heir. It is what keeps two
    /// heirs who share a name apart, in the filename the owner downloads and
    /// on the screen that hands it over.
    pub heir_id: String,
    /// The share as the heir receives it: the serialized record, which carries
    /// its own commitment and split id (ADR 0012).
    pub share: String,
}

#[derive(Serialize)]
struct Failure {
    message: String,
}

pub async fn list_vaults(State(instance): State<Arc<Instance>>, headers: HeaderMap) -> Response {
    if !authorised(&instance, &headers) {
        return no_session();
    }
    match instance.store().and_then(|store| store.list()) {
        Ok(vaults) => {
            let view: Vec<VaultView> = vaults
                .into_iter()
                .map(|v| VaultView {
                    id: v.id,
                    name: v.name,
                    threshold: v.threshold,
                    total: v.total,
                })
                .collect();
            (StatusCode::OK, Json(view)).into_response()
        }
        Err(error) => refuse(error),
    }
}

pub async fn create_vault(
    State(instance): State<Arc<Instance>>,
    headers: HeaderMap,
    Json(request): Json<CreateVault>,
) -> Response {
    if !authorised(&instance, &headers) {
        return no_session();
    }

    let heirs: Vec<Heir> = request
        .heirs
        .into_iter()
        .map(|h| Heir {
            name: h.name,
            email: h.email,
            phone: h.phone,
        })
        .collect();

    let created = iso8601_day(instance.now());
    let store = match instance.store() {
        Ok(store) => store,
        Err(error) => return refuse(error),
    };

    let new = match store.create_vault(&NewVaultRequest {
        name: &request.name,
        threshold: request.threshold,
        heirs: &heirs,
        created: &created,
    }) {
        Ok(new) => new,
        Err(error) => return refuse(error),
    };

    // The split returns one share per custodian in the order they were given,
    // which is the order the record keeps its heirs in.
    let shares = new
        .shares
        .iter()
        .zip(&new.record.heirs)
        .map(|(share, heir)| HeirShare {
            heir: share.custodian.clone(),
            heir_id: heir.id.clone(),
            share: encode_share(share),
        })
        .collect();

    (
        StatusCode::CREATED,
        Json(CreatedVault {
            vault: VaultView {
                id: new.record.id.clone(),
                name: new.record.name.clone(),
                threshold: new.record.threshold,
                total: new.record.total,
            },
            password: new.password.as_str().to_string(),
            destruction_key: new.destruction_key.as_str().to_string(),
            shares,
        }),
    )
        .into_response()
}

/// A share as its holder keeps it: JSON, which is what the unlock page parses
/// back (ADR 0015).
fn encode_share(share: &Share) -> String {
    serde_json::to_string(share).expect("a share is serializable")
}

fn authorised(instance: &Instance, headers: &HeaderMap) -> bool {
    session_token(headers).is_some_and(|token| instance.sessions().is_open(&token))
}

fn no_session() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(Failure {
            message: "no session".into(),
        }),
    )
        .into_response()
}

/// A rejected vault says what the owner can fix and nothing else. The store's
/// opaque failures stay opaque here (`crates/store/src/error.rs`).
fn refuse(error: StoreError) -> Response {
    let status = match error {
        StoreError::InvalidVault(_) => StatusCode::BAD_REQUEST,
        StoreError::UnknownVault(_) => StatusCode::NOT_FOUND,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (
        status,
        Json(Failure {
            message: error.to_string(),
        }),
    )
        .into_response()
}

/// The creation date a share carries, to the day. A share is read years later
/// by a person deciding whether it is the current one, so the hour would add
/// noise rather than meaning — and the day alone leaks less about when the
/// owner sits at the instance.
fn iso8601_day(since_epoch: std::time::Duration) -> String {
    let days = (since_epoch.as_secs() / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Howard Hinnant's `civil_from_days`, the algorithm behind every
/// days-since-epoch to calendar conversion:
/// <https://howardhinnant.github.io/date_algorithms.html#civil_from_days>
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
