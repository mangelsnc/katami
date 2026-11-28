//! The check-in pipeline's schedule (ADR 0016, ADR 0023).
//!
//! A pure function of the configuration, the stored state and the instant it
//! is asked about. It sends nothing, stores nothing and reads no clock of its
//! own, so the day the owner is declared gone can be tested without waiting
//! for it.
//!
//! Activation depends on the clock and on when the owner last checked in.
//! A provider's answer is recorded only as *the instant a send was accepted*,
//! which paces re-sends and decides whether the cycle reached anybody at all;
//! it can delay activation but never bring it forward. Whoever controls a
//! provider can therefore silence the owner's notices without moving the
//! switch.
//!
//! Time that runs backwards — an NTP correction, a restored backup, a
//! snapshot resumed — is read as no time having passed: every elapsed span is
//! saturating, so the schedule stalls until the clock catches up rather than
//! treating the jump as a span the owner failed to answer.
//!
//! Exhausting the last step does not activate: it opens the final grace
//! period of ADR 0023, and activation waits for that to run out too. A
//! cycle no provider ever accepted anything in never enters it — that is ADR
//! 0016's undelivered safeguard, and it sits ahead of the final grace rather
//! than inside it.

use std::time::Duration;

use crate::pipeline::PipelineConfig;

/// Everything the schedule reads besides the configuration and the current
/// instant. Each field is written by the instance itself; none of it is a
/// provider's word about what happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchState {
    /// The position in `steps_in_order` of the step now sending.
    pub active_step: usize,
    /// When that step became active: the last check-in for the first step of
    /// a cycle, the hand-over for any later one.
    pub step_since: Duration,
    /// The first send this step had accepted, which is when its grace period
    /// starts.
    pub grace_since: Option<Duration>,
    /// The last send attempted, accepted or not.
    pub last_attempt: Option<Duration>,
    /// Reminder offsets of the active step already sent.
    pub reminders_sent: Vec<Duration>,
    /// Whether any step of the current cycle reached the owner's provider.
    pub delivered_in_cycle: bool,
    /// When the final grace period began, once the last step ran out in a
    /// cycle that reached the owner. Activation is due one `finalGracePeriod`
    /// after this instant and is derived from nothing else.
    pub final_grace_since: Option<Duration>,
    pub activated: bool,
}

impl SwitchState {
    /// The state left by a check-in at `now`: a fresh cycle from the first
    /// step, and no activation pending.
    pub fn after_check_in(now: Duration) -> Self {
        Self {
            active_step: 0,
            step_since: now,
            grace_since: None,
            last_attempt: None,
            reminders_sent: Vec::new(),
            delivered_in_cycle: false,
            final_grace_since: None,
            activated: false,
        }
    }
}

/// What the instance is being told to do, in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Send the check-in link through the step's provider.
    SendRequest { step: usize, at: Duration },
    /// Send an "expires soon" notice through the same provider.
    SendReminder {
        step: usize,
        offset: Duration,
        at: Duration,
    },
    /// The step's grace period ended with no check-in.
    HandOver { from: usize, at: Duration },
    /// The step never had a send accepted within one grace period.
    HandOverUndelivered { from: usize, at: Duration },
    /// The last step is done and the owner was reached at least once. The
    /// owner has one `finalGracePeriod` left to answer before activation.
    FinalGraceBegins { at: Duration },
    /// The final grace period ran out with no check-in.
    Activate { at: Duration },
    /// The last step is done and no provider ever accepted a message.
    RestartUndelivered { at: Duration },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub events: Vec<Event>,
    pub state: SwitchState,
}

/// The state of a brand new instance: the first step is active and its first
/// request is one frequency away, exactly as after a check-in.
pub fn initial_state(started: Duration) -> SwitchState {
    SwitchState::after_check_in(started)
}

/// Everything due between the stored state and `now`, and the state it
/// leaves behind.
///
/// Resolving a whole downtime in one call is what keeps a long outage from
/// skipping steps: each step is handed over only after its own full grace
/// period, so the margin the owner configured holds whether the instance ran
/// continuously or not.
pub fn advance(config: &PipelineConfig, state: &SwitchState, now: Duration) -> Outcome {
    let steps = config.steps_in_order();
    let final_grace = Duration::from_secs(config.final_grace_period().as_secs());
    let mut state = state.clone();
    let mut events = Vec::new();

    // Each iteration either emits an event or stops; a hand-over is bounded
    // by the number of steps and a send by the frequency, so this terminates.
    loop {
        if state.activated {
            break;
        }
        if let Some(since) = state.final_grace_since {
            let due = since + final_grace;
            if due > now {
                break;
            }
            events.push(Event::Activate { at: due });
            state.activated = true;
            continue;
        }
        let step = steps[state.active_step];
        let frequency = Duration::from_secs(step.frequency.as_secs());
        let grace = Duration::from_secs(step.grace_period.as_secs());

        // The first step of a cycle waits a frequency; a step that took over
        // by hand-over sends at once (R1 in ADR 0016).
        let first_attempt = if state.active_step == 0 {
            state.step_since + frequency
        } else {
            state.step_since
        };

        let expiry = match state.grace_since {
            Some(since) => since + grace,
            // A step that never got through still hands over, one full grace
            // period after it first tried (ADR 0016). Counting from the first
            // attempt rather than from the hand-over is what keeps the
            // configured margin whole: a provider that fails every send must
            // not shorten the cycle below one first frequency plus every
            // grace period.
            None => first_attempt + grace,
        };

        let next_send = match state.last_attempt {
            Some(last) => last + frequency,
            None => first_attempt,
        };

        let next_reminder = next_reminder_due(step, &state, expiry);

        let Some((at, what)) = earliest(
            [
                next_reminder.map(|(offset, at)| (at, Due::Reminder(offset))),
                Some((next_send, Due::Send)),
                Some((expiry, Due::Expiry)),
            ]
            .into_iter()
            .flatten(),
        ) else {
            break;
        };
        if at > now {
            break;
        }

        match what {
            Due::Send => {
                events.push(Event::SendRequest {
                    step: state.active_step,
                    at,
                });
                state.last_attempt = Some(at);
            }
            Due::Reminder(offset) => {
                events.push(Event::SendReminder {
                    step: state.active_step,
                    offset,
                    at,
                });
                state.reminders_sent.push(offset);
            }
            Due::Expiry => {
                let undelivered = state.grace_since.is_none();
                events.push(if undelivered {
                    Event::HandOverUndelivered {
                        from: state.active_step,
                        at,
                    }
                } else {
                    Event::HandOver {
                        from: state.active_step,
                        at,
                    }
                });
                if state.active_step + 1 < steps.len() {
                    state.active_step += 1;
                    state.step_since = at;
                    state.grace_since = None;
                    state.last_attempt = None;
                    state.reminders_sent.clear();
                } else if state.delivered_in_cycle {
                    events.push(Event::FinalGraceBegins { at });
                    state.final_grace_since = Some(at);
                } else {
                    events.push(Event::RestartUndelivered { at });
                    state = SwitchState::after_check_in(at);
                }
            }
        }
    }

    Outcome { events, state }
}

/// Records that the step's provider accepted a send at `at`. The grace period
/// of a step starts here and nowhere else.
pub fn record_accepted(state: &mut SwitchState, at: Duration) {
    if state.grace_since.is_none() {
        state.grace_since = Some(at);
    }
    state.delivered_in_cycle = true;
}

/// When the next event is due, so a caller can sleep until then instead of
/// polling. `None` means the switch has activated and nothing more is due.
pub fn next_due(config: &PipelineConfig, state: &SwitchState) -> Option<Duration> {
    if state.activated {
        return None;
    }
    if let Some(since) = state.final_grace_since {
        return Some(since + Duration::from_secs(config.final_grace_period().as_secs()));
    }
    let steps = config.steps_in_order();
    let step = steps[state.active_step];
    let frequency = Duration::from_secs(step.frequency.as_secs());
    let grace = Duration::from_secs(step.grace_period.as_secs());
    let first_attempt = if state.active_step == 0 {
        state.step_since + frequency
    } else {
        state.step_since
    };
    let expiry = state.grace_since.map_or(first_attempt, |since| since) + grace;
    let next_send = match state.last_attempt {
        Some(last) => last + frequency,
        None => first_attempt,
    };
    let reminder = next_reminder_due(step, state, expiry).map(|(_, at)| at);
    earliest(
        [reminder, Some(next_send), Some(expiry)]
            .into_iter()
            .flatten()
            .map(|at| (at, ())),
    )
    .map(|(at, ())| at)
}

/// When the next request or reminder goes out if the owner does not check in
/// first. `None` once nothing more will be sent to the owner.
///
/// Found by walking the schedule from one due instant to the next. No send is
/// recorded as accepted on the way, which cannot change the answer: the walk
/// stops at the first send, so no acceptance it skips could have happened.
pub fn next_send(config: &PipelineConfig, state: &SwitchState) -> Option<Duration> {
    let mut state = state.clone();
    // A wake that sends nothing is a hand-over, the final grace beginning or
    // activation, so the number of steps bounds the walk.
    for _ in 0..config.steps_in_order().len() + 3 {
        let due = next_due(config, &state)?;
        let outcome = advance(config, &state, due);
        let sent = outcome.events.iter().find_map(|event| match event {
            Event::SendRequest { at, .. } | Event::SendReminder { at, .. } => Some(*at),
            _ => None,
        });
        if sent.is_some() {
            return sent;
        }
        state = outcome.state;
    }
    None
}

enum Due {
    Send,
    Reminder(Duration),
    Expiry,
}

fn next_reminder_due(
    step: &crate::pipeline::PipelineStep,
    state: &SwitchState,
    expiry: Duration,
) -> Option<(Duration, Duration)> {
    // A reminder says the grace period expires soon, so there is nothing to
    // remind of until a send was accepted and the grace period started.
    state.grace_since?;
    step.reminders
        .iter()
        .map(|offset| Duration::from_secs(offset.as_secs()))
        .filter(|offset| !state.reminders_sent.contains(offset))
        .map(|offset| (offset, expiry.saturating_sub(offset)))
        .min_by_key(|(offset, at)| (*at, *offset))
}

fn earliest<T>(candidates: impl Iterator<Item = (Duration, T)>) -> Option<(Duration, T)> {
    candidates.min_by_key(|(at, _)| *at)
}
