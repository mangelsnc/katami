//! The unlock address of a vault (ADR 0015's *Unlock*), open once the switch
//! has activated (ADR 0023).
//!
//! Until the switch has activated, this address answers **exactly** as an
//! address with an id no vault has. That is a scanner defence, not a
//! cryptographic one: a vault id is 128 random bits, so an id that answers
//! differently would be the one fact worth harvesting from an instance —
//! that a vault exists at all, and that its owner is still alive.
//!
//! The two cases share one function, [`closed`], rather than two that happen
//! to agree today. `unlock_address_hidden_until_activation` in
//! `tests/activation.rs` compares the status, every header and the body of
//! the two answers, and pins the status and the body to literals of its own
//! rather than to this module's constant, so a divergence fails whichever
//! side moved.

use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use eternia_core::bundle::Document;
use eternia_core::recovery::{share_to_text, unlock};
use eternia_core::threshold::Share;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::router::Instance;

/// The body an unknown id gets, and the body a closed vault gets. It names
/// neither, and it is the same `&str` in both.
const CLOSED_BODY: &str = r#"{"message":"not found"}"#;

/// What a closed vault and an unknown id both answer.
fn closed() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        )],
        Body::from(CLOSED_BODY),
    )
        .into_response()
}

/// Whether this instance's switch has fired.
///
/// An instance with no pipeline has no switch and therefore never activates:
/// `None` is closed, which is the safe direction.
fn activated(instance: &Instance) -> bool {
    instance
        .switch()
        .is_some_and(|switch| switch.state().activated)
}

/// What an heir's page needs to draw itself: how many inputs to show.
///
/// `total` and not `threshold`: ADR 0015 does not display k. The number is
/// presentation only — every share carries k in clear — but the page is not
/// the place that hands it over.
#[derive(serde::Serialize)]
struct Open {
    total: u8,
}

/// Reports whether this vault can be unlocked, and with how many inputs.
///
/// A vault that exists but has not activated, and an id no vault has, take
/// the same exit. Reading the record at all happens only after the switch is
/// known to have fired, so even the timing of a store lookup does not
/// separate the two before activation.
pub async fn describe_unlock(
    State(instance): State<Arc<Instance>>,
    Path(id): Path<String>,
) -> Response {
    if !activated(&instance) {
        return closed();
    }
    let Ok(store) = instance.store() else {
        return closed();
    };
    match store.record(&id) {
        Ok(record) => (
            StatusCode::OK,
            Json(Open {
                total: record.total,
            }),
        )
            .into_response(),
        Err(_) => closed(),
    }
}

/// The one answer every failed unlock of an open vault gets. It names no
/// input and no count: either would let the heirs learn k by bisection
/// (ADR 0015).
const UNLOCK_FAILED_BODY: &str = r#"{"message":"the vault could not be opened"}"#;

fn unlock_failed() -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        )],
        Body::from(UNLOCK_FAILED_BODY),
    )
        .into_response()
}

#[derive(serde::Deserialize)]
struct UnlockRequest {
    inputs: Vec<String>,
}

/// Opens a vault from every input the heirs entered, in one request, and
/// answers with its documents as a zip.
///
/// The body is taken as bytes and parsed only after the gate: before
/// activation a malformed body and a well-formed one take the same exit as
/// the GET. Nothing of the request is logged and nothing is written to the
/// data directory; `tests/unlock.rs` holds both.
pub async fn unlock_vault(
    State(instance): State<Arc<Instance>>,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    if !activated(&instance) {
        return closed();
    }
    let Ok(bundle) = instance.store().and_then(|store| store.bundle(&id)) else {
        return closed();
    };
    let opened = serde_json::from_slice::<UnlockRequest>(&body)
        .ok()
        .and_then(|request| {
            let inputs: Vec<String> = request.inputs.iter().map(|i| as_share_text(i)).collect();
            unlock(&bundle, &inputs).ok()
        })
        .and_then(|documents| archive(&documents));
    match opened {
        Some(zip) => {
            tracing::info!("unlock: a vault was opened");
            (
                StatusCode::OK,
                [
                    (
                        header::CONTENT_TYPE,
                        HeaderValue::from_static("application/zip"),
                    ),
                    (
                        header::CONTENT_DISPOSITION,
                        HeaderValue::from_static("attachment; filename=\"documents.zip\""),
                    ),
                ],
                zip,
            )
                .into_response()
        }
        None => {
            tracing::info!("unlock: refused");
            unlock_failed()
        }
    }
}

/// The owner hands each heir their share as JSON (`vaults.rs`), while the
/// unlock in `eternia-core` reads the one-line text form. An input that is a
/// share in JSON is rewritten to that form; anything else goes through as
/// entered, and the core alone judges whether it is usable.
fn as_share_text(input: &str) -> String {
    serde_json::from_str::<Share>(input.trim())
        .ok()
        .and_then(|share| share_to_text(&share).ok())
        .unwrap_or_else(|| input.to_string())
}

/// Every document as one stored entry, in the vault's order.
fn archive(documents: &[Document]) -> Option<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut taken = HashSet::new();
    for document in documents {
        zip.start_file(entry_name(&document.title, &mut taken), options)
            .ok()?;
        zip.write_all(document.body.as_bytes()).ok()?;
    }
    Some(zip.finish().ok()?.into_inner())
}

/// Longest title kept in an entry name, in characters.
const MAX_STEM: usize = 100;

/// A flat, unique file name for a document's title, extractable on Windows.
///
/// Titles are free text and an archive name is a path to whatever extracts
/// it, so separators of both kinds and parent references are removed rather
/// than trusted to the heir's unzip tool. Characters Windows forbids are
/// replaced, and a reserved device name is prefixed. Uniqueness ignores case,
/// because the heir's file system may.
fn entry_name(title: &str, taken: &mut HashSet<String>) -> String {
    let mut stem: String = title
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .take(MAX_STEM)
        .collect();
    while stem.contains("..") {
        stem = stem.replace("..", "_");
    }
    let stem = stem.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let stem = if stem.is_empty() {
        "document".to_string()
    } else if is_windows_device(stem.split('.').next().unwrap_or(stem).trim_end()) {
        format!("_{stem}")
    } else {
        stem.to_string()
    };

    let mut name = format!("{stem}.txt");
    let mut copy = 2;
    while !taken.insert(name.to_lowercase()) {
        name = format!("{stem} ({copy}).txt");
        copy += 1;
    }
    name
}

/// Whether Windows reserves `base` for a device, which it does whatever
/// extension follows (Microsoft, *Naming Files, Paths, and Namespaces*).
fn is_windows_device(base: &str) -> bool {
    let base = base.to_uppercase();
    match base.as_str() {
        "CON" | "PRN" | "AUX" | "NUL" => true,
        _ => ["COM", "LPT"].iter().any(|device| {
            base.strip_prefix(device).is_some_and(|port| {
                let mut chars = port.chars();
                matches!(
                    (chars.next(), chars.next()),
                    (Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None)
                )
            })
        }),
    }
}
