//! The check-in endpoints (ADR 0016).
//!
//! The whole point of the split between `GET` and `POST` is that mail
//! gateways and link scanners open URLs on their own. `GET /api/check-in/:token`
//! answers whether the token is still usable and changes nothing; only
//! `POST /api/check-in/:token` checks in. A scanner that pre-fetches every
//! link in a message therefore cannot keep the switch alive on an owner who
//! is no longer there.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::check_in::CheckInError;
use crate::router::{session_token, Instance};

#[derive(Serialize)]
struct Status {
    message: &'static str,
}

/// One answer for every unusable token: spent, from an earlier cycle, or
/// never issued. Telling the holder which would help somebody probing tokens
/// and helps the owner not at all.
const UNUSABLE: Status = Status {
    message: "this check-in link is no longer usable",
};

const NO_SWITCH: Status = Status {
    message: "no check-in pipeline is configured",
};

/// Reports whether the token is still usable, and **checks nobody in**.
pub async fn inspect_check_in(
    State(instance): State<Arc<Instance>>,
    Path(token): Path<String>,
) -> Response {
    let Some(switch) = instance.switch() else {
        return (StatusCode::NOT_FOUND, Json(NO_SWITCH)).into_response();
    };
    if switch.token().matches(&token) {
        (
            StatusCode::OK,
            Json(Status {
                message: "this check-in link is waiting for your confirmation",
            }),
        )
            .into_response()
    } else {
        (StatusCode::GONE, Json(UNUSABLE)).into_response()
    }
}

/// The confirmation button's target: this, and only this, checks in.
pub async fn accept_check_in(
    State(instance): State<Arc<Instance>>,
    Path(token): Path<String>,
) -> Response {
    let Some(switch) = instance.switch() else {
        return (StatusCode::NOT_FOUND, Json(NO_SWITCH)).into_response();
    };
    match switch.check_in_with_token(&token, instance.now()) {
        Ok(()) => checked_in(),
        Err(CheckInError::UnknownToken) => (StatusCode::GONE, Json(UNUSABLE)).into_response(),
        Err(CheckInError::Storage) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Status {
                message: "the check-in could not be recorded",
            }),
        )
            .into_response(),
    }
}

/// The owner's dashboard check-in. It needs no token because the session is
/// the proof, and it needs the session because nothing else is.
pub async fn owner_check_in(State(instance): State<Arc<Instance>>, headers: HeaderMap) -> Response {
    if !has_session(&instance, &headers) {
        return no_session();
    }
    let Some(switch) = instance.switch() else {
        return (StatusCode::NOT_FOUND, Json(NO_SWITCH)).into_response();
    };
    match switch.check_in_as_owner(instance.now()) {
        Ok(()) => checked_in(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Status {
                message: "the check-in could not be recorded",
            }),
        )
            .into_response(),
    }
}

/// The switch's state for the owner's dashboard. When the next notice goes
/// out says when the owner is expected to answer, so only the owner reads it.
pub async fn owner_switch(State(instance): State<Arc<Instance>>, headers: HeaderMap) -> Response {
    if !has_session(&instance, &headers) {
        return no_session();
    }
    let Some(switch) = instance.switch() else {
        return (StatusCode::NOT_FOUND, Json(NO_SWITCH)).into_response();
    };
    (StatusCode::OK, Json(switch.overview())).into_response()
}

fn has_session(instance: &Instance, headers: &HeaderMap) -> bool {
    session_token(headers).is_some_and(|token| instance.sessions().is_open(&token))
}

fn no_session() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(Status {
            message: "no session",
        }),
    )
        .into_response()
}

fn checked_in() -> Response {
    (
        StatusCode::OK,
        Json(Status {
            message: "checked in",
        }),
    )
        .into_response()
}
