//! The vaults an owner's session has opened with their passwords (ADR 0015).
//!
//! What is held is the unwrapped data key, per session and vault, never the
//! vault password. It is dropped on logout, when its vault is destroyed, and
//! once [`VAULT_IDLE`] passes without a document request for that vault in
//! that session. An expired key is refused at its next use and removed the
//! next time the map is touched; nothing sweeps it at the moment it expires.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eternia_store::DataKey;

use crate::throttle::Clock;

pub const VAULT_IDLE: Duration = Duration::from_secs(900);

struct Held {
    key: DataKey,
    last_used: Duration,
}

pub struct OpenVaults {
    clock: Arc<dyn Clock>,
    held: Mutex<HashMap<(String, String), Held>>,
}

impl OpenVaults {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            held: Mutex::new(HashMap::new()),
        }
    }

    pub fn hold(&self, session: &str, vault: &str, key: DataKey) {
        let now = self.clock.now();
        let mut held = self.lock(now);
        held.insert(
            (session.to_string(), vault.to_string()),
            Held {
                key,
                last_used: now,
            },
        );
    }

    /// The key this session holds for this vault, if it has not expired.
    /// Using it is what keeps it alive.
    pub fn key(&self, session: &str, vault: &str) -> Option<DataKey> {
        let now = self.clock.now();
        let mut held = self.lock(now);
        let entry = held.get_mut(&(session.to_string(), vault.to_string()))?;
        entry.last_used = now;
        Some(entry.key.clone())
    }

    pub fn close_session(&self, session: &str) {
        let now = self.clock.now();
        self.lock(now).retain(|(s, _), _| s != session);
    }

    pub fn close_vault(&self, vault: &str) {
        let now = self.clock.now();
        self.lock(now).retain(|(_, v), _| v != vault);
    }

    /// The map with every expired key already removed.
    fn lock(&self, now: Duration) -> std::sync::MutexGuard<'_, HashMap<(String, String), Held>> {
        let mut held = self
            .held
            .lock()
            .expect("the open vaults are never poisoned");
        held.retain(|_, h| now.saturating_sub(h.last_used) < VAULT_IDLE);
        held
    }
}
