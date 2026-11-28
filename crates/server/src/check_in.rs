//! Running the check-in pipeline on the instance, and accepting the owner's
//! proof of life (ADR 0016).
//!
//! [`schedule`](crate::schedule) decides *what* is due; this decides *when* to
//! ask and *who* to hand it to, keeps the answer across restarts, and takes
//! the owner's check-in.
//!
//! Two properties hold here and are each covered by a test in
//! `tests/check_in.rs`:
//!
//! * **A provider's answer cannot move activation.** A [`Delivery`] is
//!   translated into "a send was accepted at this instant" and nothing else; a
//!   failure, a retry or an error string never reaches the schedule.
//! * **Nothing is stored as an elapsed time.** Every field written to disk is
//!   an absolute instant counted from the Unix epoch, so a clock that goes
//!   backwards stalls the pipeline instead of bringing activation forward.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use crate::check_in_token::CheckInToken;
use crate::pipeline::{Channel, Delivery, Message, PipelineConfig, Provider};
use crate::schedule::{self, Event, SwitchState};

/// Subdirectory of the data directory holding the switch's state.
const SWITCH_DIR: &str = "switch";
const STATE_FILE: &str = "state.json";

/// Everything the switch keeps between restarts.
///
/// Instants are seconds since the Unix epoch, never spans since some earlier
/// event: a restored backup or an NTP correction must not be readable as time
/// the owner failed to answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredState {
    pub active_step: usize,
    pub step_since_epoch_secs: u64,
    pub grace_since_epoch_secs: Option<u64>,
    pub last_attempt_epoch_secs: Option<u64>,
    pub reminders_sent_secs: Vec<u64>,
    pub delivered_in_cycle: bool,
    #[serde(default)]
    pub final_grace_since_epoch_secs: Option<u64>,
    pub activated: bool,
    /// `None` until the owner first checks in. Neither a hand-over nor a
    /// restart after an undelivered cycle is a check-in, so this is kept
    /// apart from the schedule's own instants.
    #[serde(default)]
    pub last_check_in_epoch_secs: Option<u64>,
    /// Providers whose step handed over without a single accepted send. One
    /// stays listed, across check-ins and restarts, until a send through it
    /// is accepted: a check-in proves the owner is there, not that the
    /// provider works.
    #[serde(default)]
    pub undelivered_providers: Vec<String>,
    pub token: CheckInToken,
}

impl StoredState {
    fn from_switch(state: &SwitchState, token: &CheckInToken) -> Self {
        Self {
            active_step: state.active_step,
            step_since_epoch_secs: state.step_since.as_secs(),
            grace_since_epoch_secs: state.grace_since.map(|at| at.as_secs()),
            last_attempt_epoch_secs: state.last_attempt.map(|at| at.as_secs()),
            reminders_sent_secs: state.reminders_sent.iter().map(Duration::as_secs).collect(),
            delivered_in_cycle: state.delivered_in_cycle,
            final_grace_since_epoch_secs: state.final_grace_since.map(|at| at.as_secs()),
            activated: state.activated,
            last_check_in_epoch_secs: None,
            undelivered_providers: Vec::new(),
            token: token.clone(),
        }
    }

    /// The schedule's new state, keeping what the schedule does not own.
    fn advanced_to(&self, state: &SwitchState) -> Self {
        Self {
            last_check_in_epoch_secs: self.last_check_in_epoch_secs,
            undelivered_providers: self.undelivered_providers.clone(),
            ..Self::from_switch(state, &self.token)
        }
    }

    /// A fresh cycle from a check-in at `now`, under a new token.
    fn checked_in(&self, now: Duration) -> Self {
        Self {
            last_check_in_epoch_secs: Some(now.as_secs()),
            undelivered_providers: self.undelivered_providers.clone(),
            ..Self::from_switch(&SwitchState::after_check_in(now), &CheckInToken::generate())
        }
    }

    fn to_switch(&self) -> SwitchState {
        SwitchState {
            active_step: self.active_step,
            step_since: Duration::from_secs(self.step_since_epoch_secs),
            grace_since: self.grace_since_epoch_secs.map(Duration::from_secs),
            last_attempt: self.last_attempt_epoch_secs.map(Duration::from_secs),
            reminders_sent: self
                .reminders_sent_secs
                .iter()
                .copied()
                .map(Duration::from_secs)
                .collect(),
            delivered_in_cycle: self.delivered_in_cycle,
            final_grace_since: self.final_grace_since_epoch_secs.map(Duration::from_secs),
            activated: self.activated,
        }
    }
}

/// Why a check-in was refused. The caller is told only that the link is no
/// longer usable: which of the two it was is of no use to the owner and of
/// some use to anyone probing tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckInError {
    /// The token is not the current cycle's, or has already been spent.
    UnknownToken,
    Storage,
}

/// The state of the switch as the instance holds it, plus the file it is
/// mirrored into.
pub struct Switch {
    config: PipelineConfig,
    directory: PathBuf,
    state: Mutex<StoredState>,
}

impl Switch {
    /// Loads the stored state, or starts a fresh cycle at `now` if there is
    /// none.
    ///
    /// A state file that cannot be read is treated as absent. The alternative
    /// — refusing to start — leaves the owner with an instance that will not
    /// run, and a fresh cycle is the safe direction: it postpones activation
    /// rather than bringing it forward.
    pub fn open(
        config: PipelineConfig,
        data_directory: &Path,
        now: Duration,
    ) -> std::io::Result<Self> {
        let directory = data_directory.join(SWITCH_DIR);
        std::fs::create_dir_all(&directory)?;
        restrict_to_owner(&directory)?;

        let path = directory.join(STATE_FILE);
        let stored = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<StoredState>(&bytes).ok())
            .unwrap_or_else(|| {
                StoredState::from_switch(&schedule::initial_state(now), &CheckInToken::generate())
            });

        let switch = Self {
            config,
            directory,
            state: Mutex::new(stored),
        };
        switch.persist()?;
        Ok(switch)
    }

    pub fn state(&self) -> StoredState {
        self.locked().clone()
    }

    pub fn token(&self) -> CheckInToken {
        self.locked().token.clone()
    }

    pub fn state_path(&self) -> PathBuf {
        self.directory.join(STATE_FILE)
    }

    /// Everything due up to `now`, sent through the providers.
    ///
    /// The provider's answer is folded back in only as the instant a send was
    /// accepted; a `Failed` is recorded as an attempt and nothing more, which
    /// is what keeps a broken provider from moving the day of activation.
    pub fn tick(&self, providers: &dyn ProviderSet, base_url: &str, now: Duration) -> Vec<Event> {
        let mut stored = self.locked();
        let mut state = stored.to_switch();
        let outcome = schedule::advance(&self.config, &state, now);
        state = outcome.state.clone();

        let steps = self.config.steps_in_order();
        let mut undelivered = stored.undelivered_providers.clone();
        for event in &outcome.events {
            let (step, at, kind) = match event {
                Event::SendRequest { step, at } => (*step, *at, Notice::Request),
                Event::SendReminder { step, at, .. } => (*step, *at, Notice::Reminder),
                Event::HandOverUndelivered { from, .. } => {
                    if let Some(declared) = steps.get(*from) {
                        if !undelivered.contains(&declared.provider) {
                            undelivered.push(declared.provider.clone());
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(declared) = steps.get(step) else {
                continue;
            };
            let message = self.compose(kind, base_url, &stored.token);
            if providers.send(&declared.provider, &message) == Delivery::Accepted {
                schedule::record_accepted(&mut state, at);
                undelivered.retain(|provider| *provider != declared.provider);
            }
        }

        *stored = StoredState {
            undelivered_providers: undelivered,
            ..stored.advanced_to(&state)
        };
        drop(stored);
        let _ = self.persist();
        outcome.events
    }

    /// When the next event is due, so the runner can sleep until then.
    pub fn next_due(&self, now: Duration) -> Option<Duration> {
        self.next_due_at().map(|at| at.saturating_sub(now))
    }

    /// The absolute instant the schedule has next due, counted from the Unix
    /// epoch. `None` means the switch has activated and nothing more is due.
    pub fn next_due_at(&self) -> Option<Duration> {
        schedule::next_due(&self.config, &self.locked().to_switch())
    }

    /// Accepts a check-in presented with a token. The token must be the
    /// current cycle's and unspent; a new one is issued for the cycle that
    /// starts here, which is what retires every earlier link.
    pub fn check_in_with_token(&self, offered: &str, now: Duration) -> Result<(), CheckInError> {
        let mut stored = self.locked();
        if !stored.token.matches(offered) {
            return Err(CheckInError::UnknownToken);
        }
        *stored = stored.checked_in(now);
        drop(stored);
        self.persist().map_err(|_| CheckInError::Storage)
    }

    /// Accepts a check-in from the logged-in owner, who has already proved who
    /// they are with the session.
    pub fn check_in_as_owner(&self, now: Duration) -> Result<(), CheckInError> {
        let mut stored = self.locked();
        *stored = stored.checked_in(now);
        drop(stored);
        self.persist().map_err(|_| CheckInError::Storage)
    }

    /// What the owner's dashboard shows of the switch. Every instant comes
    /// from the stored state or the schedule; nothing here reads a clock.
    pub fn overview(&self) -> Overview {
        let stored = self.state();
        let state = stored.to_switch();
        let steps = self.config.steps_in_order();
        let active = steps.get(stored.active_step).map(|step| ActiveStep {
            order: step.order,
            provider: step.provider.clone(),
            channel: self.config.channel_of(&step.provider).map(channel_name),
        });
        let undelivered: Vec<String> = stored
            .undelivered_providers
            .iter()
            .filter(|provider| steps.iter().any(|step| step.provider == **provider))
            .cloned()
            .collect();
        Overview {
            last_check_in: stored.last_check_in_epoch_secs,
            active_step: active,
            next_send: schedule::next_send(&self.config, &state).map(|at| at.as_secs()),
            undelivered: !undelivered.is_empty(),
            undelivered_providers: undelivered,
            final_grace_ends_at: state
                .final_grace_since
                .filter(|_| !state.activated)
                .map(|since| since.as_secs() + self.config.final_grace_period().as_secs()),
            activated: stored.activated,
        }
    }

    fn compose(&self, kind: Notice, base_url: &str, token: &CheckInToken) -> Message {
        let link = token.link(base_url).into_string();
        let (subject, body) = match kind {
            Notice::Request => (
                "Eternia: confirm you are there",
                format!("Open this link and press the button to check in:\n\n{link}\n"),
            ),
            Notice::Reminder => (
                "Eternia: your check-in expires soon",
                format!("Your check-in period is about to end. Confirm here:\n\n{link}\n"),
            ),
        };
        Message {
            recipient: self.recipient(),
            subject: subject.to_string(),
            body,
        }
    }

    fn recipient(&self) -> String {
        self.config
            .email
            .clone()
            .or_else(|| self.config.phone_number.clone())
            .unwrap_or_default()
    }

    fn persist(&self) -> std::io::Result<()> {
        let path = self.state_path();
        let encoded = serde_json::to_vec_pretty(&*self.locked())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(&path, encoded)?;
        restrict_to_owner(&path)
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, StoredState> {
        self.state
            .lock()
            .expect("the switch state is never poisoned")
    }
}

/// The switch as the owner's dashboard reads it. Instants are seconds since
/// the Unix epoch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub last_check_in: Option<u64>,
    pub active_step: Option<ActiveStep>,
    /// When the next notice goes out if the owner does not check in first.
    pub next_send: Option<u64>,
    pub undelivered: bool,
    pub undelivered_providers: Vec<String>,
    pub final_grace_ends_at: Option<u64>,
    pub activated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActiveStep {
    pub order: u32,
    pub provider: String,
    pub channel: Option<&'static str>,
}

fn channel_name(channel: Channel) -> &'static str {
    match channel {
        Channel::Mail => "mail",
        Channel::Sms => "sms",
    }
}

enum Notice {
    Request,
    Reminder,
}

/// The providers a step can name, looked up by the id in the configuration.
pub trait ProviderSet: Send + Sync {
    fn send(&self, provider_id: &str, message: &Message) -> Delivery;
}

/// The providers the configuration declares, each built once.
pub struct ConfiguredProviders {
    providers: Vec<(String, Arc<dyn Provider>)>,
}

impl ConfiguredProviders {
    pub fn new(providers: Vec<(String, Arc<dyn Provider>)>) -> Self {
        Self { providers }
    }
}

impl ProviderSet for ConfiguredProviders {
    fn send(&self, provider_id: &str, message: &Message) -> Delivery {
        match self
            .providers
            .iter()
            .find(|(id, _)| id == provider_id)
            .map(|(_, provider)| provider)
        {
            Some(provider) => provider.send(message),
            None => Delivery::Failed(format!("no provider is built for {provider_id}")),
        }
    }
}

#[cfg(unix)]
fn restrict_to_owner(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mut permissions = std::fs::metadata(path)?.permissions();
    let mode = permissions.mode();
    permissions.set_mode(mode & 0o700);
    std::fs::set_permissions(path, permissions)
}

#[cfg(not(unix))]
fn restrict_to_owner(_path: &Path) -> std::io::Result<()> {
    Ok(())
}
