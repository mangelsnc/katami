//! The instance's HTTP boundary: login, logout, health, and the owner's area.
//!
//! Nothing here opens a vault. The login proves who is driving the instance;
//! a vault is opened by its own password, which the instance never holds
//! (ADR 0015).

use std::sync::{Arc, Mutex, MutexGuard};

use axum::extract::State;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use eternia_store::Store;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::assets::serve_embedded;
use crate::check_in::Switch;
use crate::check_in_routes::{accept_check_in, inspect_check_in, owner_check_in, owner_switch};
use crate::config::Config;
use crate::documents::{add_document, delete_document, list_documents, read_document};
use crate::open_vaults::OpenVaults;
use crate::session::{Sessions, COOKIE_NAME};
use crate::throttle::{Clock, SystemClock, Throttle, MAX_FAILURES, WINDOW};
use crate::unlock_routes::{describe_unlock, unlock_vault};
use crate::vaults::{create_vault, destroy_vault, list_vaults, open_vault};

pub struct Instance {
    config: Config,
    sessions: Sessions,
    open_vaults: OpenVaults,
    writes: Mutex<()>,
    throttle: Throttle,
    clock: Arc<dyn Clock>,
    switch: Option<Arc<Switch>>,
}

impl Instance {
    pub fn new(config: Config) -> Self {
        Self::with_clock(config, Arc::new(SystemClock))
    }

    pub fn with_clock(config: Config, clock: Arc<dyn Clock>) -> Self {
        Self {
            config,
            sessions: Sessions::new(),
            open_vaults: OpenVaults::new(Arc::clone(&clock)),
            writes: Mutex::new(()),
            throttle: Throttle::new(Arc::clone(&clock)),
            clock,
            switch: None,
        }
    }

    /// Opens the switch from the data directory, resuming the stored cycle.
    ///
    /// An instance with no `[pipeline]` keeps no switch at all, and its
    /// check-in endpoints answer that none is configured: there is no silent
    /// default clock running behind the owner's back.
    pub fn with_switch(mut self) -> std::io::Result<Self> {
        if let Some(pipeline) = self.config.pipeline.clone() {
            let now = self.clock.now();
            self.switch = Some(Arc::new(Switch::open(
                pipeline,
                &self.config.data_directory,
                now,
            )?));
        }
        Ok(self)
    }

    pub fn switch(&self) -> Option<&Arc<Switch>> {
        self.switch.as_ref()
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub(crate) fn sessions(&self) -> &Sessions {
        &self.sessions
    }

    pub fn open_vaults(&self) -> &OpenVaults {
        &self.open_vaults
    }

    /// Held by every write to a vault: adding or deleting a document reads
    /// the whole bundle and writes it back, so two writers unserialised would
    /// lose one's change, and a write after a destroy would recreate the
    /// vault's file.
    pub(crate) fn writes(&self) -> MutexGuard<'_, ()> {
        // It guards no data, only order: a writer that panicked left no state
        // in it to distrust.
        self.writes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(crate) fn now(&self) -> std::time::Duration {
        self.clock.now()
    }

    /// The data directory, opened per request rather than held.
    ///
    /// Opening it here is what makes a directory that disappears under a
    /// running instance a failed request instead of a handle onto a path that
    /// no longer exists.
    pub(crate) fn store(&self) -> eternia_store::Result<Store> {
        Store::open(&self.config.data_directory)
    }
}

#[derive(Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

/// A refused login, carrying the limits the throttle enforces so the page
/// never states them on its own.
///
/// A wrong username and a wrong password get the same 401, so the login never
/// tells an attacker which half they already have. A throttled attempt gets
/// 429 before any credential is compared, so it says nothing about them
/// (Q-052).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoginRefused {
    message: &'static str,
    max_failures: u32,
    window_seconds: u64,
}

fn login_refused(status: StatusCode, message: &'static str) -> Response {
    let body = LoginRefused {
        message,
        max_failures: MAX_FAILURES,
        window_seconds: WINDOW.as_secs(),
    };
    (status, Json(body)).into_response()
}

pub fn router(instance: Arc<Instance>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/owner/session", get(owner_session))
        .route("/api/owner/vaults", get(list_vaults).post(create_vault))
        .route("/api/owner/vaults/{id}/open", post(open_vault))
        .route("/api/owner/vaults/{id}/destroy", post(destroy_vault))
        .route(
            "/api/owner/vaults/{id}/documents",
            get(list_documents).post(add_document),
        )
        .route(
            "/api/owner/vaults/{id}/documents/{document}",
            get(read_document).delete(delete_document),
        )
        .route("/api/owner/check-in", post(owner_check_in))
        .route("/api/owner/switch", get(owner_switch))
        // A GET here reports the token's state and changes nothing; the
        // cycle moves only on the POST (ADR 0016).
        .route(
            "/api/check-in/{token}",
            get(inspect_check_in).post(accept_check_in),
        )
        // Closed until the switch fires, and closed in exactly the way an
        // unknown id is closed (ADR 0015).
        .route("/api/unlock/{id}", get(describe_unlock).post(unlock_vault))
        .fallback(serve_embedded)
        .layer(axum::middleware::from_fn(secure_headers))
        .with_state(instance)
}

async fn health() -> Json<Message> {
    Json(Message { message: "ok" })
}

async fn login(
    State(instance): State<Arc<Instance>>,
    Json(credentials): Json<Credentials>,
) -> Response {
    if !instance.throttle.allows_attempt() {
        return login_refused(StatusCode::TOO_MANY_REQUESTS, "too many failed logins");
    }

    if !credentials_match(&instance.config, &credentials) {
        instance.throttle.record_failure();
        return login_refused(StatusCode::UNAUTHORIZED, "login refused");
    }

    instance.throttle.record_success();
    let token = instance.sessions.open();
    let cookie = session_cookie(&token, instance.config.serves_https());
    (
        StatusCode::OK,
        [(header::SET_COOKIE, cookie)],
        Json(Message {
            message: "logged in",
        }),
    )
        .into_response()
}

async fn logout(State(instance): State<Arc<Instance>>, headers: axum::http::HeaderMap) -> Response {
    if let Some(token) = session_token(&headers) {
        instance.sessions.close(&token);
        instance.open_vaults.close_session(&token);
    }
    (
        StatusCode::OK,
        [(
            header::SET_COOKIE,
            format!("{COOKIE_NAME}=; Path=/; Max-Age=0; HttpOnly; SameSite=Strict"),
        )],
        Json(Message {
            message: "logged out",
        }),
    )
        .into_response()
}

async fn owner_session(
    State(instance): State<Arc<Instance>>,
    headers: axum::http::HeaderMap,
) -> Response {
    match session_token(&headers) {
        Some(token) if instance.sessions.is_open(&token) => (
            StatusCode::OK,
            Json(Message {
                message: "session open",
            }),
        )
            .into_response(),
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(Message {
                message: "no session",
            }),
        )
            .into_response(),
    }
}

/// Both halves are always compared, and in constant time, so neither the
/// answer nor its timing says which half was wrong.
fn credentials_match(config: &Config, offered: &Credentials) -> bool {
    let user_ok = config
        .owner_username
        .as_bytes()
        .ct_eq(offered.username.as_bytes());
    let password_ok = config
        .owner_password
        .as_str()
        .as_bytes()
        .ct_eq(offered.password.as_bytes());
    (user_ok & password_ok).into()
}

fn session_cookie(token: &str, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Strict{secure}")
}

pub(crate) fn session_token(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .map(|(_, value)| value.to_string())
}

/// No remote origin is reachable from any page this instance serves: the
/// frontend is embedded and served from this same origin (ADR 0019), so every
/// source is `'self'` and nothing needs an exception.
const CSP: &str = concat!(
    "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self'; ",
    "connect-src 'self'; font-src 'self'; object-src 'none'; frame-ancestors 'none'; ",
    "base-uri 'self'; form-action 'self'"
);

async fn secure_headers(request: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    // An unlock page shows plaintext documents; a cache between the heir and
    // the instance must not keep a copy.
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
