//! The check-in pipeline's schedule under a pinned clock (ADR 0016, ADR 0023).
//!
//! A timing error here is a false positive: the heirs told to unlock while
//! the owner is alive. Every rule of ADR 0016's `Semantics` is a test, and so
//! is every rule of ADR 0023's final grace period.

use std::time::Duration;

use eternia_server::config::Config;
use eternia_server::pipeline::PipelineConfig;
use eternia_server::schedule::{advance, next_due, record_accepted, Event, SwitchState};

const DAY: u64 = 86_400;

fn days(n: u64) -> Duration {
    Duration::from_secs(n * DAY)
}

/// Two steps: a weekly mail with a 30-day grace and reminders at 7 and 1 days
/// before it ends, then a two-daily SMS with a 10-day grace.
fn two_step_pipeline() -> PipelineConfig {
    pipeline_of(
        r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"

[[pipeline.notificationPipeline]]
order = 1
provider = "primary-mail"
frequency = "7d"
gracePeriod = "30d"
reminders = ["7d", "1d"]

[[pipeline.notificationPipeline]]
order = 2
provider = "backup-sms"
frequency = "2d"
gracePeriod = "10d"
"#,
    )
}

/// Three steps, so that skipping one is visible: a 5-day mail with a 10-day
/// grace, then two 2-day steps with 6- and 4-day graces.
fn three_step_pipeline() -> PipelineConfig {
    pipeline_of(
        r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"

[[pipeline.notificationPipeline]]
order = 1
provider = "primary-mail"
frequency = "5d"
gracePeriod = "10d"

[[pipeline.notificationPipeline]]
order = 2
provider = "backup-sms"
frequency = "2d"
gracePeriod = "6d"

[[pipeline.notificationPipeline]]
order = 3
provider = "primary-mail"
frequency = "2d"
gracePeriod = "4d"
"#,
    )
}

/// The same two steps with an explicit `finalGracePeriod`, so a test can pin
/// a final grace the configuration states rather than the default.
fn two_step_pipeline_with_final_grace(final_grace: &str) -> PipelineConfig {
    pipeline_of(&format!(
        r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"
finalGracePeriod = "{final_grace}"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"

[[pipeline.notificationPipeline]]
order = 1
provider = "primary-mail"
frequency = "7d"
gracePeriod = "30d"
reminders = ["7d", "1d"]

[[pipeline.notificationPipeline]]
order = 2
provider = "backup-sms"
frequency = "2d"
gracePeriod = "10d"
"#
    ))
}

fn pipeline_of(text: &str) -> PipelineConfig {
    let config = Config::parse(text).expect("the configuration is valid");
    let pipeline = config
        .pipeline
        .expect("the configuration declares a pipeline");
    pipeline.validate().expect("the pipeline is valid");
    pipeline
}

/// Runs the schedule forward to `now` in one-day ticks, accepting every send
/// the instant it is due, which is what a working provider does.
fn run_delivering(config: &PipelineConfig, from: Duration, until: Duration) -> Run {
    run(config, from, until, |_| true)
}

struct Run {
    events: Vec<Event>,
    state: SwitchState,
}

impl Run {
    fn activations(&self) -> Vec<Duration> {
        activations(&self.events)
    }

    fn final_grace_beginnings(&self) -> Vec<Duration> {
        final_grace_beginnings(&self.events)
    }
}

/// The final grace period the configuration implies, so a test asserting on
/// activation never restates a constant the source could drift from.
fn final_grace(config: &PipelineConfig) -> Duration {
    Duration::from_secs(config.final_grace_period().as_secs())
}

fn final_grace_beginnings(events: &[Event]) -> Vec<Duration> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::FinalGraceBegins { at } => Some(*at),
            _ => None,
        })
        .collect()
}

fn activations(events: &[Event]) -> Vec<Duration> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Activate { at } => Some(*at),
            _ => None,
        })
        .collect()
}

fn run(
    config: &PipelineConfig,
    from: Duration,
    until: Duration,
    accepts: impl Fn(usize) -> bool,
) -> Run {
    let mut state = SwitchState::after_check_in(from);
    let mut events = Vec::new();
    let mut tick = from;
    while tick <= until {
        let outcome = advance(config, &state, tick);
        state = outcome.state;
        for event in &outcome.events {
            if let Event::SendRequest { step, at } = event {
                if accepts(*step) {
                    record_accepted(&mut state, *at);
                }
            }
        }
        events.extend(outcome.events);
        tick += Duration::from_secs(3_600);
    }
    Run { events, state }
}

fn sends_of_step(events: &[Event], step: usize) -> Vec<Duration> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::SendRequest { step: s, at } if *s == step => Some(*at),
            _ => None,
        })
        .collect()
}

#[test]
fn first_request_one_frequency_after_check_in() {
    let config = two_step_pipeline();
    let check_in = days(100);
    let state = SwitchState::after_check_in(check_in);

    let just_before = advance(&config, &state, check_in + days(7) - Duration::from_secs(1));
    assert_eq!(
        just_before.events,
        Vec::new(),
        "a request went out before one frequency had passed since the check-in"
    );

    let at_frequency = advance(&config, &state, check_in + days(7));
    assert_eq!(
        at_frequency.events,
        vec![Event::SendRequest {
            step: 0,
            at: check_in + days(7)
        }],
        "the first request is not exactly one first-step frequency after the check-in"
    );
}

#[test]
fn active_step_resends_every_frequency() {
    let config = two_step_pipeline();
    let check_in = days(0);
    let run = run_delivering(&config, check_in, days(29));

    let sends = sends_of_step(&run.events, 0);
    assert_eq!(
        sends,
        vec![days(7), days(14), days(21), days(28)],
        "the active step did not re-send every frequency while its grace period ran"
    );
}

#[test]
fn reminders_fire_before_grace_end() {
    let config = two_step_pipeline();
    let check_in = days(0);
    let run = run_delivering(&config, check_in, days(40));

    // The grace period starts at the first accepted send, on day 7, so it
    // ends on day 37 and the reminders are 7 and 1 days before that.
    let reminders: Vec<(Duration, Duration)> = run
        .events
        .iter()
        .filter_map(|event| match event {
            Event::SendReminder { offset, at, .. } => Some((*offset, *at)),
            _ => None,
        })
        .collect();
    assert_eq!(
        reminders,
        vec![(days(7), days(30)), (days(1), days(36))],
        "the reminders did not fire at the end of the grace period minus each offset"
    );
}

#[test]
fn grace_expiry_hands_over_to_next_step() {
    let config = two_step_pipeline();
    let run = run_delivering(&config, days(0), days(38));

    // First accepted send on day 7, 30-day grace, so hand-over on day 37.
    assert!(
        run.events.contains(&Event::HandOver {
            from: 0,
            at: days(37)
        }),
        "the first step did not hand over one grace period after its first accepted send: {:?}",
        run.events
    );
    assert_eq!(
        sends_of_step(&run.events, 1),
        vec![days(37)],
        "the step that became active did not send at once"
    );
    assert_eq!(run.state.active_step, 1);
}

#[test]
fn undelivered_step_hands_over_after_one_grace() {
    let config = two_step_pipeline();
    // The first step's provider never accepts anything.
    let run = run(&config, days(0), days(38), |step| step != 0);

    assert!(
        run.events.contains(&Event::HandOverUndelivered {
            from: 0,
            at: days(37)
        }),
        "a step with no accepted send did not hand over as undelivered one grace period after becoming active: {:?}",
        run.events
    );
    assert!(
        !run.events
            .iter()
            .any(|event| matches!(event, Event::HandOver { from: 0, .. })),
        "a step that never delivered handed over as if it had"
    );
}

#[test]
fn activation_fires_once_after_last_step() {
    let config = two_step_pipeline();
    let run = run_delivering(&config, days(0), days(120));

    // Hand-over on day 37, second step accepted at once, 10-day grace, so the
    // last step runs out on day 47 and the final grace period starts there.
    assert_eq!(
        run.final_grace_beginnings(),
        vec![days(47)],
        "the final grace period did not begin when the last step ran out: {:?}",
        run.events
    );
    assert_eq!(
        run.activations(),
        vec![days(47) + final_grace(&config)],
        "activation did not fire exactly once one final grace period after the last step: {:?}",
        run.events
    );
    assert_eq!(
        next_due(&config, &run.state),
        None,
        "the schedule still has work due after activation"
    );
}

#[test]
fn no_activation_when_every_step_was_undelivered() {
    let config = two_step_pipeline();
    let run = run(&config, days(0), days(50), |_| false);

    assert_eq!(
        run.activations(),
        Vec::new(),
        "the heirs were notified although no provider ever accepted a message"
    );
    assert!(
        run.events
            .contains(&Event::RestartUndelivered { at: days(47) }),
        "the cycle did not restart after every step was undelivered: {:?}",
        run.events
    );
    assert_eq!(
        run.state.active_step, 0,
        "the cycle did not restart from the first step"
    );
}

#[test]
fn check_in_resets_the_cycle() {
    let config = two_step_pipeline();

    // Left alone, this cycle runs out: day 7 first send, 30-day grace,
    // hand-over on day 37, 10-day grace, so the last step is done on day 47.
    let untouched = run_delivering(&config, days(0), days(60));
    assert_eq!(
        untouched.final_grace_beginnings(),
        vec![days(47)],
        "left alone the cycle's last step does not run out on day 47, so this test proves nothing"
    );
    let last_step_ends = untouched.final_grace_beginnings()[0];

    // The owner clicks three days before that, deep into the second step and
    // before the final grace period of ADR 0023 has anything to cancel.
    let check_in = last_step_ends - days(3);
    let before = run_delivering(&config, days(0), check_in);
    assert_eq!(
        before.state.active_step, 1,
        "the cycle has not reached the second step by the day of the check-in"
    );

    let resumed = run_delivering(
        &config,
        check_in,
        last_step_ends + final_grace(&config) + days(13),
    );
    assert_eq!(
        resumed.state.active_step, 0,
        "a check-in did not return the pipeline to the first step"
    );
    assert_eq!(
        final_grace_beginnings(&resumed.events),
        Vec::new(),
        "a check-in did not cancel the cycle the last step was three days from finishing"
    );
    assert_eq!(
        activations(&resumed.events),
        Vec::new(),
        "a check-in did not cancel the activation the cycle was heading for"
    );
    assert_eq!(
        sends_of_step(&resumed.events, 0)
            .into_iter()
            .take(2)
            .collect::<Vec<_>>(),
        vec![check_in + days(7), check_in + days(14)],
        "the requests after the check-in are not one frequency apart from it"
    );
}

#[test]
fn downtime_cannot_skip_a_step() {
    let config = three_step_pipeline();

    // A year of downtime in which no provider ever accepted anything.
    let unreached = advance(&config, &SwitchState::after_check_in(days(0)), days(365));
    assert_eq!(
        unreached
            .events
            .iter()
            .filter(|event| matches!(event, Event::Activate { .. }))
            .count(),
        0,
        "a long downtime activated although no step ever had a send accepted: {:?}",
        unreached.events
    );

    // The same downtime after the first step's provider accepted once, on
    // day 5. Each step must still take its own full grace period.
    let mut state = SwitchState::after_check_in(days(0));
    state = advance(&config, &state, days(5)).state;
    record_accepted(&mut state, days(5));
    let resumed = advance(&config, &state, days(365));

    let handovers: Vec<Event> = resumed
        .events
        .iter()
        .filter(|event| {
            matches!(
                event,
                Event::HandOver { .. } | Event::HandOverUndelivered { .. }
            )
        })
        .cloned()
        .collect();
    assert_eq!(
        handovers,
        vec![
            Event::HandOver {
                from: 0,
                at: days(15)
            },
            Event::HandOverUndelivered {
                from: 1,
                at: days(21)
            },
            Event::HandOverUndelivered {
                from: 2,
                at: days(25)
            },
        ],
        "resuming after downtime did not hand over one step at a time"
    );
    assert_eq!(
        final_grace_beginnings(&resumed.events),
        vec![days(25)],
        "the later steps did not each get their own full grace period before the final grace began"
    );
    assert_eq!(
        activations(&resumed.events),
        vec![days(25) + final_grace(&config)],
        "activation did not wait one final grace period after the last step ran out"
    );
}

/// The safety margin of ADR 0016, over generated configurations and event
/// sequences: whatever the providers do, activation never comes sooner after
/// the last check-in than the first step's frequency plus every grace period.
#[test]
fn activation_never_precedes_the_configured_margin() {
    let mut seed = 0x5eed_1234_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    for case in 0..500u32 {
        // Two steps is now the shortest valid pipeline: a pipeline needs at
        // least one mail step and one SMS step (ADR 0023).
        let step_count = 2 + (next() % 3) as usize;
        let mut steps = String::new();
        let mut margin = Duration::ZERO;
        let mut first_frequency = Duration::ZERO;
        for order in 1..=step_count {
            let frequency = 1 + next() % 9;
            let grace = frequency + 1 + next() % 20;
            let reminder = 1 + next() % (grace - 1);
            if order == 1 {
                first_frequency = days(frequency);
            }
            margin += days(grace);
            let provider = if order % 2 == 1 {
                "primary-mail"
            } else {
                "backup-sms"
            };
            steps.push_str(&format!(
                r#"
[[pipeline.notificationPipeline]]
order = {order}
provider = "{provider}"
frequency = "{frequency}d"
gracePeriod = "{grace}d"
reminders = ["{reminder}d"]
"#
            ));
        }
        let config = pipeline_of(&format!(
            r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"
{steps}"#
        ));

        let check_in = days(next() % 1_000);
        let acceptance = next();
        let run = run(
            &config,
            check_in,
            check_in + margin + first_frequency + days(60),
            |step| acceptance >> (step % 32) & 1 == 1,
        );

        let floor = check_in + first_frequency + margin;
        for at in run.activations() {
            assert!(
                at >= floor,
                "case {case}: activation at {at:?} precedes the configured margin {floor:?}"
            );
        }
    }
}

/// A clock that jumps backwards — an NTP correction, a restored backup, a
/// snapshot resumed — must never shorten the owner's margin. Nothing is due
/// until the clock passes the instants already recorded.
#[test]
fn a_backwards_clock_brings_nothing_forward() {
    let config = two_step_pipeline();
    let mut state = SwitchState::after_check_in(days(100));
    let outcome = advance(&config, &state, days(107));
    state = outcome.state;
    record_accepted(&mut state, days(107));

    let rewound = advance(&config, &state, days(50));
    assert_eq!(
        rewound.events,
        Vec::new(),
        "a clock jumping backwards made events due"
    );
    assert_eq!(
        rewound.state, state,
        "a clock jumping backwards changed the stored state"
    );

    // And the hand-over still waits for the original grace period to end.
    let forward = advance(&config, &state, days(136));
    assert_eq!(
        forward.events,
        vec![
            Event::SendRequest {
                step: 0,
                at: days(114)
            },
            Event::SendRequest {
                step: 0,
                at: days(121)
            },
            Event::SendRequest {
                step: 0,
                at: days(128)
            },
            Event::SendReminder {
                step: 0,
                offset: days(7),
                at: days(130)
            },
            Event::SendRequest {
                step: 0,
                at: days(135)
            },
            Event::SendReminder {
                step: 0,
                offset: days(1),
                at: days(136)
            },
        ],
        "the schedule after a backwards clock is not the one the recorded instants imply"
    );
}

/// Activation is a function of the clock, the check-ins and the configuration
/// alone. A provider that fails every send can delay the cycle but cannot
/// move the moment the switch fires, and a provider that claims success it
/// never had has no channel into the decision.
#[test]
fn provider_failures_never_bring_activation_forward() {
    let config = two_step_pipeline();
    let all_accepting = run_delivering(&config, days(0), days(200));

    for pattern in 0..4u32 {
        let run = run(&config, days(0), days(200), |step| pattern >> step & 1 == 1);
        for at in run.activations() {
            assert!(
                all_accepting
                    .activations()
                    .iter()
                    .all(|baseline| at >= *baseline),
                "pattern {pattern}: a failing provider moved activation to {at:?}, sooner than {:?}",
                all_accepting.activations()
            );
        }
    }
}

/// The two instants this file's two-step pipeline runs on: the last step
/// finishes on day 47 under a provider that accepts everything (day 7 first
/// send, 30-day grace, hand-over on day 37, 10-day grace).
const LAST_STEP_ENDS: u64 = 47;

#[test]
fn final_grace_begins_when_the_last_step_expires() {
    let config = two_step_pipeline_with_final_grace("20d");
    let last_step_ends = days(LAST_STEP_ENDS);

    let run = run_delivering(&config, days(0), last_step_ends);

    assert_eq!(
        run.final_grace_beginnings(),
        vec![last_step_ends],
        "the final grace period did not begin at the instant the last step's grace expired: {:?}",
        run.events
    );
    assert_eq!(
        run.activations(),
        Vec::new(),
        "activation fired at the last step's expiry instead of opening the final grace period"
    );
    assert_eq!(
        run.state.final_grace_since,
        Some(last_step_ends),
        "the final grace period was not recorded as the absolute instant it began"
    );
    assert!(
        !run.state.activated,
        "the switch is activated while the final grace period is still running"
    );
}

#[test]
fn activation_follows_the_final_grace_period() {
    let config = two_step_pipeline_with_final_grace("20d");
    let final_grace = final_grace(&config);
    let due = days(LAST_STEP_ENDS) + final_grace;

    let state = run_delivering(&config, days(0), days(LAST_STEP_ENDS)).state;
    assert_eq!(
        state.final_grace_since,
        Some(days(LAST_STEP_ENDS)),
        "the final grace period has not begun, so this test proves nothing"
    );

    let just_before = advance(&config, &state, due - Duration::from_secs(1));
    assert_eq!(
        activations(&just_before.events),
        Vec::new(),
        "activation fired before the configured final grace period had run out"
    );

    let at_due = advance(&config, &state, due);
    assert_eq!(
        activations(&at_due.events),
        vec![due],
        "activation did not fire exactly one final grace period after it began: {:?}",
        at_due.events
    );

    let long_after = advance(&config, &at_due.state, due + final_grace + days(365));
    assert_eq!(
        activations(&long_after.events),
        Vec::new(),
        "activation fired a second time after the switch had already activated"
    );
}

#[test]
fn a_check_in_inside_the_final_grace_cancels_activation() {
    let config = two_step_pipeline_with_final_grace("20d");
    let final_grace = final_grace(&config);
    let began = days(LAST_STEP_ENDS);
    let state = run_delivering(&config, days(0), began).state;
    assert_eq!(
        state.final_grace_since,
        Some(began),
        "the final grace period has not begun, so this test proves nothing"
    );

    // Every day of the final grace period, including the instant it began and
    // the last second before activation is due.
    let mut instants = vec![began, began + final_grace - Duration::from_secs(1)];
    let mut at = began;
    while at < began + final_grace {
        instants.push(at);
        at += days(1);
    }

    for check_in in instants {
        let resumed = SwitchState::after_check_in(check_in);
        assert_eq!(
            resumed.final_grace_since, None,
            "a check-in at {check_in:?} left the final grace period running"
        );
        assert_eq!(
            resumed.active_step, 0,
            "a check-in at {check_in:?} did not start a fresh cycle from the first step"
        );

        // Up to the last second before the *fresh* cycle could activate in its
        // own right: anything emitted here belongs to the cancelled cycle.
        let after = run_delivering(
            &config,
            check_in,
            check_in + days(LAST_STEP_ENDS) + final_grace - Duration::from_secs(1),
        );
        assert_eq!(
            activations(&after.events),
            Vec::new(),
            "a check-in at {check_in:?} inside the final grace period did not cancel activation"
        );
        assert_eq!(
            sends_of_step(&after.events, 0).first(),
            Some(&(check_in + days(7))),
            "the cycle after a check-in at {check_in:?} did not restart from the first step"
        );
    }
}

/// ADR 0023 clause 4: ADR 0016's undelivered safeguard composes *ahead of*
/// the final grace period. A cycle nobody was reached in restarts at the last
/// step's expiry and never notifies the owner that they are presumed gone
/// through the providers that have just been shown not to work.
#[test]
fn an_undelivered_cycle_never_enters_the_final_grace() {
    let config = two_step_pipeline_with_final_grace("20d");
    let final_grace = final_grace(&config);
    let run = run(
        &config,
        days(0),
        days(LAST_STEP_ENDS) + final_grace + days(30),
        |_| false,
    );

    assert!(
        run.events
            .contains(&Event::RestartUndelivered { at: days(47) }),
        "a cycle no provider accepted anything in did not restart at the last step's expiry: {:?}",
        run.events
    );
    assert_eq!(
        run.final_grace_beginnings(),
        Vec::new(),
        "a cycle that reached nobody entered the final grace period: {:?}",
        run.events
    );
    assert_eq!(
        run.activations(),
        Vec::new(),
        "a cycle that reached nobody activated the switch: {:?}",
        run.events
    );
    assert_eq!(
        run.state.final_grace_since, None,
        "a cycle that reached nobody recorded a final grace period"
    );
}

#[test]
fn a_zero_final_grace_reproduces_the_previous_timing() {
    let config = two_step_pipeline_with_final_grace("0s");
    assert!(
        final_grace(&config).is_zero(),
        "the configuration's explicit 0s final grace was not kept"
    );
    let last_step_ends = days(LAST_STEP_ENDS);

    let run = run_delivering(&config, days(0), last_step_ends);

    assert_eq!(
        run.events
            .iter()
            .filter(|event| matches!(
                event,
                Event::FinalGraceBegins { .. } | Event::Activate { .. }
            ))
            .cloned()
            .collect::<Vec<_>>(),
        vec![
            Event::FinalGraceBegins { at: last_step_ends },
            Event::Activate { at: last_step_ends },
        ],
        "a zero final grace period did not emit both events at the last step's expiry, in order: {:?}",
        run.events
    );
    assert!(
        run.state.activated,
        "a zero final grace period left the switch unactivated"
    );
}

#[test]
fn downtime_cannot_skip_the_final_grace() {
    let config = two_step_pipeline_with_final_grace("20d");
    let final_grace = final_grace(&config);

    // The instance records one accepted send on day 7 and is then down for a
    // year: longer than every step's grace plus the final grace together.
    let mut state = SwitchState::after_check_in(days(0));
    state = advance(&config, &state, days(7)).state;
    record_accepted(&mut state, days(7));

    let resumed = advance(&config, &state, days(365));

    let decisive: Vec<Event> = resumed
        .events
        .iter()
        .filter(|event| {
            matches!(
                event,
                Event::FinalGraceBegins { .. } | Event::Activate { .. }
            )
        })
        .cloned()
        .collect();
    assert_eq!(
        decisive,
        vec![
            Event::FinalGraceBegins {
                at: days(LAST_STEP_ENDS)
            },
            Event::Activate {
                at: days(LAST_STEP_ENDS) + final_grace
            },
        ],
        "resuming after a long downtime did not emit both events at the instants they were due: {:?}",
        resumed.events
    );
}

/// ADR 0023's margin: the guaranteed span after the owner's last check-in is
/// the first step's frequency, plus every step's grace period, plus the final
/// grace period. Generated over configurations and provider behaviours,
/// because what has to hold is the bound and not one arithmetic example.
#[test]
fn activation_never_precedes_the_margin_including_the_final_grace() {
    let mut seed = 0x5eed_4321_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    let mut activations_seen = 0usize;
    for case in 0..500u32 {
        let step_count = 2 + (next() % 3) as usize;
        let mut steps = String::new();
        let mut margin = Duration::ZERO;
        let mut first_frequency = Duration::ZERO;
        for order in 1..=step_count {
            let frequency = 1 + next() % 9;
            let grace = frequency + 1 + next() % 20;
            let reminder = 1 + next() % (grace - 1);
            if order == 1 {
                first_frequency = days(frequency);
            }
            margin += days(grace);
            let provider = if order % 2 == 1 {
                "primary-mail"
            } else {
                "backup-sms"
            };
            steps.push_str(&format!(
                r#"
[[pipeline.notificationPipeline]]
order = {order}
provider = "{provider}"
frequency = "{frequency}d"
gracePeriod = "{grace}d"
reminders = ["{reminder}d"]
"#
            ));
        }
        // Zero included: the bound must hold where the final grace adds nothing.
        let configured_final_grace = next() % 15;
        let config = pipeline_of(&format!(
            r#"
ownerUsername = "owner"
ownerPassword = "a-password-only-the-owner-knows"
dataDirectory = "/var/lib/eternia"
publicBaseUrl = "https://eternia.example"
language = "en"

[pipeline]
email = "owner@example.org"
phoneNumber = "+34600000000"
finalGracePeriod = "{configured_final_grace}d"

[[pipeline.mailProviders]]
id = "primary-mail"
type = "outbox"

[[pipeline.smsProviders]]
id = "backup-sms"
type = "outbox"
{steps}"#
        ));
        assert_eq!(
            final_grace(&config),
            days(configured_final_grace),
            "case {case}: the configured final grace period was not the one read back"
        );

        let check_in = days(next() % 1_000);
        let acceptance = next();
        let run = run(
            &config,
            check_in,
            check_in + first_frequency + margin + final_grace(&config) + days(60),
            |step| acceptance >> (step % 32) & 1 == 1,
        );

        let floor = check_in + first_frequency + margin + final_grace(&config);
        for at in run.activations() {
            activations_seen += 1;
            assert!(
                at >= floor,
                "case {case}: activation at {at:?} precedes the margin {floor:?}, which includes \
                 a final grace period of {:?}",
                final_grace(&config)
            );
        }
    }

    assert!(
        activations_seen > 0,
        "no generated case activated at all, so the bound was never exercised"
    );
}

#[test]
fn a_backwards_clock_during_the_final_grace_brings_nothing_forward() {
    let config = two_step_pipeline_with_final_grace("20d");
    let final_grace = final_grace(&config);
    let began = days(LAST_STEP_ENDS);
    let state = run_delivering(&config, days(0), began).state;
    assert_eq!(
        state.final_grace_since,
        Some(began),
        "the final grace period has not begun, so this test proves nothing"
    );

    let rewound = advance(&config, &state, days(1));
    assert_eq!(
        rewound.events,
        Vec::new(),
        "a clock jumping backwards during the final grace period made events due"
    );
    assert_eq!(
        rewound.state, state,
        "a clock jumping backwards during the final grace period changed the stored state"
    );

    // Back to normal: activation is still due one full final grace period
    // after the recorded instant, not after the clock's detour.
    let recovered = advance(&config, &rewound.state, began + final_grace);
    assert_eq!(
        activations(&recovered.events),
        vec![began + final_grace],
        "activation after a backwards clock is not the one the recorded instant implies: {:?}",
        recovered.events
    );
}

#[test]
fn next_due_points_at_the_end_of_the_final_grace() {
    let config = two_step_pipeline_with_final_grace("20d");
    let final_grace = final_grace(&config);
    let began = days(LAST_STEP_ENDS);
    let state = run_delivering(&config, days(0), began).state;
    assert_eq!(
        state.final_grace_since,
        Some(began),
        "the final grace period has not begun, so this test proves nothing"
    );

    let due = next_due(&config, &state).expect("something is due while the final grace runs");
    assert_eq!(
        due,
        began + final_grace,
        "next_due during the final grace period is not the instant activation is due"
    );
    assert_eq!(
        activations(&advance(&config, &state, due - Duration::from_secs(1)).events),
        Vec::new(),
        "a runner woken one second before next_due would already have activated"
    );
    assert_eq!(
        activations(&advance(&config, &state, due).events),
        vec![due],
        "a runner woken at next_due does not find activation due"
    );
}
