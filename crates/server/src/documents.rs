//! The documents of a vault, for the session that opened it (ADR 0015).
//!
//! Every handler takes the data key the session holds for the vault, never a
//! password. An unknown vault answers 404 before the key is looked up, as the
//! other vault endpoints do; a known one this session has not opened answers
//! the same refusal as a wrong password.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use eternia_store::{DataKey, Error as StoreError, Store};
use serde::{Deserialize, Serialize};

use crate::router::Instance;
use crate::vaults::{refuse, OwnerSession};

#[derive(Deserialize)]
pub struct NewDocument {
    pub title: String,
    pub body: String,
}

#[derive(Serialize)]
pub struct DocumentSummaryView {
    pub id: String,
    pub title: String,
}

#[derive(Serialize)]
pub struct DocumentView {
    pub id: String,
    pub title: String,
    pub body: String,
}

#[derive(Serialize)]
struct Created {
    id: String,
}

pub async fn list_documents(
    State(instance): State<Arc<Instance>>,
    OwnerSession(session): OwnerSession,
    Path(id): Path<String>,
) -> Response {
    let (store, key) = match opened(&instance, &session, &id) {
        Ok(opened) => opened,
        Err(error) => return refuse(error),
    };
    match store.list_documents_with(&id, &key) {
        Ok(documents) => {
            let view: Vec<DocumentSummaryView> = documents
                .into_iter()
                .map(|d| DocumentSummaryView {
                    id: d.id,
                    title: d.title,
                })
                .collect();
            (StatusCode::OK, Json(view)).into_response()
        }
        Err(error) => refuse(error),
    }
}

pub async fn add_document(
    State(instance): State<Arc<Instance>>,
    OwnerSession(session): OwnerSession,
    Path(id): Path<String>,
    Json(request): Json<NewDocument>,
) -> Response {
    let _writes = instance.writes();
    let (store, key) = match opened(&instance, &session, &id) {
        Ok(opened) => opened,
        Err(error) => return refuse(error),
    };
    match store.add_document_with(&id, &key, &request.title, &request.body) {
        Ok(document) => (StatusCode::CREATED, Json(Created { id: document })).into_response(),
        Err(error) => refuse(error),
    }
}

pub async fn read_document(
    State(instance): State<Arc<Instance>>,
    OwnerSession(session): OwnerSession,
    Path((id, document)): Path<(String, String)>,
) -> Response {
    let (store, key) = match opened(&instance, &session, &id) {
        Ok(opened) => opened,
        Err(error) => return refuse(error),
    };
    match store.read_document_with(&id, &key, &document) {
        Ok(d) => (
            StatusCode::OK,
            Json(DocumentView {
                id: d.id,
                title: d.title,
                body: d.body,
            }),
        )
            .into_response(),
        Err(error) => refuse(error),
    }
}

pub async fn delete_document(
    State(instance): State<Arc<Instance>>,
    OwnerSession(session): OwnerSession,
    Path((id, document)): Path<(String, String)>,
) -> Response {
    let _writes = instance.writes();
    let (store, key) = match opened(&instance, &session, &id) {
        Ok(opened) => opened,
        Err(error) => return refuse(error),
    };
    match store.delete_document_with(&id, &key, &document) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => refuse(error),
    }
}

/// A vault this session holds no key for fails as [`StoreError::Opaque`], so
/// it is refused exactly as a wrong password is.
fn opened(instance: &Instance, session: &str, id: &str) -> Result<(Store, DataKey), StoreError> {
    let store = instance.store()?;
    store.record(id)?;
    let key = instance
        .open_vaults()
        .key(session, id)
        .ok_or(StoreError::Opaque)?;
    Ok((store, key))
}
