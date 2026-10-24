//! Throttling of repeated failed logins.
//!
//! The instance is reachable from the public internet (ADR 0018) and its only
//! login is a password a person chose, so the rate at which that password can
//! be guessed is part of its strength.

use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Time as the throttle reads it, so a test can pin it instead of sleeping.
pub trait Clock: Send + Sync {
    fn now(&self) -> Duration;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
    }
}

/// A clock a test moves by hand.
#[derive(Default)]
pub struct PinnedClock(Mutex<Duration>);

impl PinnedClock {
    pub fn advance(&self, by: Duration) {
        *self.0.lock().expect("the pinned clock is never poisoned") += by;
    }
}

impl Clock for PinnedClock {
    fn now(&self) -> Duration {
        *self.0.lock().expect("the pinned clock is never poisoned")
    }
}

pub const MAX_FAILURES: u32 = 5;
pub const WINDOW: Duration = Duration::from_secs(900);

pub struct Throttle {
    clock: Arc<dyn Clock>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    failures: u32,
    first_failure: Duration,
}

impl Throttle {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            state: Mutex::new(State::default()),
        }
    }

    /// Whether a login attempt may even be compared against the credentials.
    pub fn allows_attempt(&self) -> bool {
        let mut state = self.state.lock().expect("the throttle is never poisoned");
        self.expire(&mut state);
        state.failures < MAX_FAILURES
    }

    pub fn record_failure(&self) {
        let mut state = self.state.lock().expect("the throttle is never poisoned");
        self.expire(&mut state);
        if state.failures == 0 {
            state.first_failure = self.clock.now();
        }
        state.failures += 1;
    }

    pub fn record_success(&self) {
        let mut state = self.state.lock().expect("the throttle is never poisoned");
        *state = State::default();
    }

    fn expire(&self, state: &mut State) {
        if state.failures > 0 && self.clock.now().saturating_sub(state.first_failure) >= WINDOW {
            *state = State::default();
        }
    }
}
