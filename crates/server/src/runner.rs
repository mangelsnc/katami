//! The loop that drives the check-in pipeline while the instance is up
//! (ADR 0016).
//!
//! It owns no schedule of its own: it asks the switch when the next event is
//! due, sleeps that long, and ticks. Deciding what is due stays in
//! [`schedule`](crate::schedule), which is pure, so nothing here needs a test
//! that waits for real time to pass.

use std::sync::Arc;
use std::time::Duration;

use crate::check_in::{ProviderSet, Switch};
use crate::throttle::Clock;

/// How long to sleep when the switch has nothing due, and the ceiling on any
/// single sleep. A long wait is cut into shorter ones so that a check-in
/// received meanwhile shortens the next tick instead of being noticed a month
/// later.
const MAX_SLEEP: Duration = Duration::from_secs(60);

pub async fn run(
    switch: Arc<Switch>,
    providers: Arc<dyn ProviderSet>,
    clock: Arc<dyn Clock>,
    base_url: String,
) {
    loop {
        let now = clock.now();
        for event in switch.tick(providers.as_ref(), &base_url, now) {
            tracing::info!("check-in pipeline: {event:?}");
        }
        let wait = switch
            .next_due(clock.now())
            .unwrap_or(MAX_SLEEP)
            .min(MAX_SLEEP);
        tokio::time::sleep(wait.max(Duration::from_secs(1))).await;
    }
}
