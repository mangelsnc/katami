//! The loop that drives the check-in pipeline while the instance is up
//! (ADR 0016).
//!
//! It owns no schedule of its own: it asks the switch when the next event is
//! due, sleeps that long, and ticks. Deciding what is due stays in
//! [`schedule`](crate::schedule), which is pure, so nothing here needs a test
//! that waits for real time to pass.
//!
//! Acting on [`Event::Activate`] is this module's other job, and it is the
//! only place the heirs are told. The event comes out of the schedule, which
//! reads the clock and the owner's own check-ins; no provider's answer
//! produces one.

use std::sync::Arc;
use std::time::Duration;

use crate::activation;
use crate::check_in::{ProviderSet, Switch};
use crate::config::Language;
use crate::schedule::Event;
use crate::throttle::Clock;
use eternia_store::Store;

/// How long to sleep when the switch has nothing due, and the ceiling on any
/// single sleep. A long wait is cut into shorter ones so that a check-in
/// received meanwhile shortens the next tick instead of being noticed a month
/// later.
const MAX_SLEEP: Duration = Duration::from_secs(60);

/// Everything activation needs that the check-in loop does not.
pub struct Heirs {
    pub data_directory: std::path::PathBuf,
    pub pipeline: crate::pipeline::PipelineConfig,
    pub language: Language,
}

pub async fn run(
    switch: Arc<Switch>,
    providers: Arc<dyn ProviderSet>,
    clock: Arc<dyn Clock>,
    base_url: String,
    heirs: Arc<Heirs>,
) {
    loop {
        let now = clock.now();
        let events = switch.tick(providers.as_ref(), &base_url, now);
        on_events(&events, &heirs, providers.as_ref(), &base_url);
        let wait = switch
            .next_due(clock.now())
            .unwrap_or(MAX_SLEEP)
            .min(MAX_SLEEP);
        tokio::time::sleep(wait.max(Duration::from_secs(1))).await;
    }
}

/// What one tick's events cause. Separated from the loop so the step from
/// "the schedule said activate" to "the heirs were told" is reachable from a
/// test without waiting for real time
/// (`heirs_are_told_only_when_the_schedule_activates`).
///
/// [`Event::Activate`] is the only event that tells anyone. A hand-over, a
/// re-send or an undelivered restart is the owner's own pipeline still
/// running, and telling the heirs then is the false positive the whole
/// design exists to avoid.
pub fn on_events(
    events: &[Event],
    heirs: &Heirs,
    providers: &dyn ProviderSet,
    base_url: &str,
) -> usize {
    let mut activations = 0;
    for event in events {
        tracing::info!("check-in pipeline: {event:?}");
        if matches!(event, Event::Activate { .. }) {
            activations += 1;
            notify(heirs, providers, base_url);
        }
    }
    activations
}

/// Tells every heir, and records what happened without acting on it. An heir
/// no provider accepted is logged by vault and heir id, never by address: a
/// log line is the one place a notice could leak who the heirs are.
fn notify(heirs: &Heirs, providers: &dyn ProviderSet, base_url: &str) {
    let store = match Store::open(&heirs.data_directory) {
        Ok(store) => store,
        Err(error) => {
            tracing::error!("activation: the vaults cannot be read: {error}");
            return;
        }
    };
    match activation::notify_heirs(&store, &heirs.pipeline, providers, base_url, heirs.language) {
        Ok(report) => {
            for notified in report {
                match notified.accepted_by {
                    Some(provider) => tracing::info!(
                        "activation: vault {} heir {} accepted by {provider}",
                        notified.vault_id,
                        notified.heir_id
                    ),
                    None => tracing::error!(
                        "activation: vault {} heir {} reached no provider",
                        notified.vault_id,
                        notified.heir_id
                    ),
                }
            }
        }
        Err(error) => tracing::error!("activation: the heirs could not be told: {error}"),
    }
}
