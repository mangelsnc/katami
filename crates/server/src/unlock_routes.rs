//! The unlock address of a vault (ADR 0015's *Unlock*, ADR 0016's
//! *Activation*).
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

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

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
