//! Owner sessions: a random token held in memory, never written to disk.

use std::collections::HashSet;
use std::sync::Mutex;

use rand::Rng;
use subtle::ConstantTimeEq;

pub const COOKIE_NAME: &str = "eternia_session";

/// 256 bits from the operating system's CSPRNG, hex encoded.
const TOKEN_BYTES: usize = 32;

#[derive(Default)]
pub struct Sessions {
    open: Mutex<HashSet<String>>,
}

impl Sessions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&self) -> String {
        let mut raw = [0u8; TOKEN_BYTES];
        rand::rng().fill_bytes(&mut raw);
        let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        self.open
            .lock()
            .expect("the session set is never poisoned")
            .insert(token.clone());
        token
    }

    pub fn is_open(&self, token: &str) -> bool {
        self.open
            .lock()
            .expect("the session set is never poisoned")
            .iter()
            .any(|known| bool::from(known.as_bytes().ct_eq(token.as_bytes())))
    }

    pub fn close(&self, token: &str) {
        self.open
            .lock()
            .expect("the session set is never poisoned")
            .remove(token);
    }
}
