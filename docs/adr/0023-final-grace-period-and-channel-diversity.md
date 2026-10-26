---
status: proposed
date: 2026-10-25
deciders: [mangel]
consulted: []
informed: []
---

# A final grace period, two distinct channel types, and late cancellation

Supersedes [ADR 0016](0016-check-in-pipeline-for-the-dead-mans-switch.md) once
accepted.

## Context and Problem Statement

ADR 0016 is **accepted**, and its semantics are implemented: `schedule.rs`
computes the pipeline as a pure function, `pipeline.rs` validates the
configuration, and T-033 built activation. The owner has since changed three
things about it and settled a fourth that 0016 left open.

The owner's words, 2026-10-25, translated as ADR 0022 translates theirs:

> "SMS as part of the heartbeat channels: email and SMS, the user decides which
> flow to use, but must use at least two distinct channels. When the first
> channel fails it activates the second, if the second fails it activates the
> third, and so on for as many channels as are configured."

> "I want a final grace period. I want to cover a specific scenario: someone
> 'kidnaps' the person leaving the estate until the heartbeats expire, denying
> them mobile access, computers and so on. I want them to have the option of
> configuring a 'grace period' to 'escape' from the situation."

> "When the last channel fails it should warn that you are considered dead at
> this point, and you already know you configured a grace period. It is like
> the delayed opening of a bank vault."

> "I like your proposals, and late cancellation until the vault is opened."

Most of the first quote is already ADR 0016: the ordered pipeline with
hand-over on failure *is* "when the first channel fails it activates the second", and
`smsProviders` and `Channel::Sms` already exist with their own validation rule.
What is new there is a **minimum**: at least two channels, which 0016 does not
require — its only rule is that the pipeline is not empty, so a single mail step
validates today.

The other three are changes to what 0016 decided. A **final grace period after
the last step** contradicts 0016's "activation happens when the last step has
expired"; the final notice needs a delivery rule 0016 does not have; and "late
cancellation until the vault opens" narrows 0016's assumption 5, which says a
check-in after activation closes the unlock pages with no stated end.

### Why this supersedes rather than amends

ADR 0022 amended 0019 in place because it answered a question 0019 had left
open and changed nothing 0019 had decided. This is the other case. ADR 0016 is
`accepted`, four tasks (T-030 to T-033) were written against its `Semantics`
section as a contract, and this decision **contradicts** the central sentence of
that section: exhausting the last step is no longer activation. Editing an
accepted ADR under tasks that cite it would leave no record of what the
implementation was built to, and would make the shipped behaviour of `advance`
look like a defect against its own ADR rather than a superseded state. So: a
new ADR, and 0016 becomes `superseded by 0023` on acceptance. 0016 stays the
record of the pipeline's base semantics, every one of which this ADR keeps
except where it says otherwise.

## Decision Drivers

* ADR 0005's finding, still standing: **a false positive is the worst failure
  of the product** — and a final grace period only ever delays activation, so
  it moves in the safe direction
* The owner's scenario: coercion, and the far more frequent hospital, detention
  or travel case
* **The software is public and the owner's configuration is not secret to
  whoever holds them.** Any delay this ADR adds can be waited out by a patient
  attacker. The design must say so rather than imply a protection it does not
  give
* ADR 0016's safeguard against undelivered pipelines, which the owner's
  description of the new flow does not mention and did not ask to remove
* `schedule.rs` is pure: `advance(config, state, now)` holds no clock, and every
  span is derived from recorded absolute instants, so a clock that runs
  backwards brings nothing forward. That property survives this change

## Considered Options

For telling the owner the final grace period has begun:

* **N1. Through the channel that just failed**, since that is the pipeline's
  last position
* **N2. On the dashboard only**
* **N3. Through every configured channel, and on the dashboard**

For stopping an activation that should not have happened:

* **C1. A check-in cancels only until the activation event fires** (ADR 0016 as
  implemented in spirit)
* **C2. A check-in cancels until a vault is actually opened** — the owner's
  "late cancellation until the vault is opened"
* **C3. A duress signal**: a second token that appears to confirm life while
  freezing the instance or silently activating it

## Decision Outcome

Chosen: **N3** for the notice, **C2** for cancellation, a **minimum of two
distinct channel types**, and a **final grace period defaulting to 7 days**.

### 1. At least two distinct channel types

A valid pipeline names steps on **at least two different channel types** — at
least one mail step and at least one SMS step. Two mail steps to two addresses
do not satisfy it.

Two steps of any kind would have been the weaker reading. The failure this
guards against is the one that actually happens: the owner loses the mail
account, and then every mail step fails together, however many addresses are
behind them. A channel type is the unit of correlated failure, so it is the unit
the minimum counts.

`validate()` gains one rejection, checked after the existing per-step rules so
a configuration with a worse problem still reports that problem first:

* **`SingleChannelType`** — every step in the pipeline resolves to the same
  `Channel`. The message names the channel the pipeline is missing.

The existing rejections are unchanged, and two of them already carry part of
this weight: a mail step still needs `email`, and an SMS step still needs
`phoneNumber`, so a pipeline that satisfies the new rule necessarily configures
both of the owner's addresses.

This is a **breaking configuration change**: a single-channel pipeline that
validates today stops validating. That is deliberate and it is why the error
message has to say what to add rather than only what is wrong. It also makes
SMS delivery load-bearing for the MVP, which it was not under 0016 — see
*Consequences*.

### 2. A final grace period

A new configuration field beside `notificationPipeline`:

* **`finalGracePeriod`** — a duration. **Default: `7d`** when the field is
  absent. `0s` is accepted and means ADR 0016's behaviour exactly: the pipeline
  activates as soon as the last step is done.

The default is not zero because most owners will never set this field, and the
case it covers — three weeks in hospital, a detention, a country with no
coverage — is the one that will actually occur. A seven-day default costs an
owner who truly died seven days of delay, which is nothing against the cost of
a false positive.

**Where it sits in the state machine.** Today the last step's expiry emits
`Activate`. It now emits a new event, and activation moves behind a new phase:

```
step 1 ... step n  ──last step expires──>  FINAL GRACE  ──finalGracePeriod──>  ACTIVATE
                                                │
                                           check-in
                                                ↓
                                          fresh cycle
```

* **`FinalGraceBegins { at }`** is emitted when the last step has expired or
  been undelivered **and ADR 0016's reached-at-least-once condition holds**
  (see 4 below). The state records `final_grace_since = at`.
* **`Activate { at }`** is emitted at `final_grace_since + finalGracePeriod`,
  once.
* A check-in at any point during the final grace period cancels it and starts a
  fresh cycle from the first step, exactly as a check-in during any step does.
* The final grace period is **in addition to** every step's own grace period,
  not instead of one. The guaranteed margin after the owner's last check-in
  becomes the first step's `frequency`, plus the sum of every step's
  `gracePeriod`, plus `finalGracePeriod`. ADR 0016's property that this margin
  cannot be shortened by a link scanner, a provider outage or downtime of the
  instance holds unchanged, and so does T-031's generated check of it, with the
  new term added.
* When `finalGracePeriod` is `0s`, `FinalGraceBegins` and `Activate` are emitted
  at the same instant and in that order, so the two phases stay one code path.
* **Downtime does not skip it.** Like every other span, it is derived from a
  recorded absolute instant, so an instance that was down for longer than the
  final grace period emits both events on start, in order, and a clock that
  runs backwards stalls rather than advancing.

**What this buys, and what it does not.** It does not defeat a patient
attacker. The source is public, the duration is the owner's own configuration,
and someone holding the owner can read it off the instance or simply wait. The
owner accepted this explicitly. What it genuinely covers is the frequent case:
an absence longer than the pipeline's margin that ends before the final grace
period does. **The security of this design does not come from the delay being
secret**, and no document may claim otherwise. The owner's own image is a bank
vault's delayed opening — which also protects nobody against a thief willing to
wait, and is useful anyway.

### 3. How the owner is told the final grace has begun

On `FinalGraceBegins`, the instance:

* **sends the notice through every configured provider**, mail and SMS, not
  only the step that last failed. The last channel just failed, so a notice
  through it may not arrive; and the notice must reach whichever device the
  owner regains first.
* **shows the state on the dashboard**: that the final grace period is running,
  when it ends, and the check-in button.

The dashboard is the half that does not depend on a channel. It is where the
owner looks the moment they recover any device, and it hands nothing to anyone
who is not already logged in.

The notice says that the switch is about to fire, when, and how to stop it. It
carries no vault name, no heir, no share and no unlock link — the heirs are not
notified until activation, and a message sent to a phone that may be in someone
else's hands must not describe the estate. For the same reason it is
**deliberately sent to a phone an attacker may hold**: that is the cost of
reaching an owner who has been released, and it is why the notice content is
this thin.

### 4. ADR 0016's undelivered safeguard is preserved

0016 says, and this ADR keeps word for word in effect:

> Activation happens when the last step has expired or been undelivered, **and
> at least one step of the cycle had a send accepted**. If every step was
> undelivered, the owner was never reached: the instance does not activate,
> starts again from the first step, and shows the failure on the owner's
> dashboard.

The owner's description of the new flow did not mention it; it was raised with
them and not withdrawn, so it stands.

**It composes ahead of the final grace period, not inside it.** A cycle in which
no provider ever accepted a message still emits `RestartUndelivered` at the last
step's expiry and **never enters the final grace period at all**. The final
grace is a delay before activation, so it is pointless where activation was
never going to happen: entering it would notify the owner that they are presumed
dead through the very providers that have just been shown not to work, and then
restart anyway.

So the condition on `FinalGraceBegins` is exactly 0016's condition on
`Activate`, and `Activate` now carries no condition of its own beyond the final
grace period having elapsed without a check-in.

A consequence worth naming: the notice of clause 3 goes out through every
configured provider at a moment when at least one provider has accepted
something this cycle, but possibly not the one the owner can actually read. The
dashboard is the remedy and the only one available.

### 5. Late cancellation, until the vault opens

ADR 0016 assumption 5 said a check-in after activation closes the unlock pages
again, with no stated end. This fixes the end:

* **A check-in cancels an activation up to the moment a vault is opened** — the
  instant k valid shares have been entered for that vault and its contents have
  been released.
* Cancelling closes every vault's unlock address again and starts a fresh cycle
  from the first step.
* **An unlock already completed cannot be undone.** Where vaults open at
  different times, a check-in cancels those not yet opened and does nothing
  about those already open.

#### The owner's premise and ADR 0015 disagree, and the disagreement is not settled here

The owner's framing was that opening is not an instant: heirs receive links and
enter shares over days, the vault opens when the k-th share arrives, and so at
the moment of a cancellation the instance has already seen some shares.

**That is not the unlock ADR 0015 describes.** Its assumption 3 is that *heirs
unlock in one sitting* — all shares are entered on one page and submitted
together — and T-034's `scope.out` excludes "entering shares from separate
devices over time" on exactly that ground. Under ADR 0015 as written there is no
accumulation: the instance holds the shares for the length of one request and
either opens the vault or does not, so a cancellation can never find partial
shares waiting. The window the owner described does not exist in the current
design.

**The owner settled this on 2026-10-26: unlock stays one sitting**, and gave a
reason the design did not have. In most real uses one of the shareholders will
be a **notary or comparable professional**, and the opening is an event those
people already hold in person, with everyone present. One sitting is not a
constraint the product imposes on them — it is what they were going to do
anyway. The convenience of letting heirs drift in over days buys nothing for
the case the product is actually for, and costs the instance holding recovery
material for days for an owner who may be alive.

Recorded as a correction, because the question reached the owner through an
error: they were told heirs enter shares over days, which is not what ADR 0015
says. They approved a consequence derived from that mistake before it was
caught. The decision above is theirs with the premise corrected, and Q-008 —
which asks the same question from ADR 0015's side — is answered by it.

The rule below therefore governs the one-sitting case; the accumulation branch
is kept because it states what would have to be built if that assumption is
ever revisited:

* **If unlock stays one sitting (ADR 0015 as written):** cancellation is simple.
  Every vault not yet opened closes, nothing partial is held, and the only
  exposure is of shares submitted in a request that was in flight.
* **If unlock ever accumulates shares across sittings:** the rule below governs,
  and it must be built at the same time as the accumulation, never after.

**The rule, in both cases: no share survives a cancellation.** Shares the
instance is holding for an unlock that has not completed are discarded at the
cancellation, and a later activation starts from nothing. They are never
retained "just in case" the switch fires again — retaining them would mean the
instance holds recovery material for an owner who has just proved they are
alive. An heir who had already entered a share has to enter it again, and the
interface tells them so rather than silently losing it.

Q-032 records the contradiction for the owner.

**What the heirs see.** An heir who opens their link after a cancellation sees
the same response as an unknown vault id — the unlock address is closed again
and reveals nothing, which is ADR 0016's rule for before activation, applied
after one. Heirs already notified are **not** told that the activation was
cancelled: no message is sent. Telling them would confirm to anyone holding the
owner that a cancellation happened, and would mean the instance sends mail about
a person who is alive and has just said so.

### 6. SMS is sent from a numeric sender, never a name

An SMS whose sender is text — `ETERNIA` rather than a number — is **blocked
outright** by Spanish operators unless the name is pre-registered in the CNMC
*Registro de Alias*, mandatory since 15 September 2026 under Orden
TDF/149/2025. Registration requires a tax ID, a legal representative and proof
of a legitimate claim to the name (a registered trademark, a trade name, a
Commercial Registry entry or a domain), and takes up to a month. The provider
is expressly forbidden from supplying the holder's details on the sender's
behalf.

For an individual self-hosting a dead man's switch that is not a path. A
**purely numeric sender falls outside the regulation** and needs no
registration at all, in Spain or anywhere else found.

So the numeric sender is a decision, not a default: Eternia sends from a
number, and the configuration offers no way to set an alphanumeric sender.
This is recorded as a decision precisely because it looks like a cosmetic
shortcoming — a later reader will be tempted to "improve" it into a branded
sender and will silently break delivery to every Spanish number. If a
deployment ever needs a name, registering it is the owner's own undertaking
and the code should not make it easy by accident.

The same shape is spreading: other EU states may follow Spain, and the numeric
default protects against that too. The enforcement date already moved twice
(7 June, then 15 September 2026), interpretation is still settling, and this
exemption is the load-bearing assumption of the whole SMS path, so
**`make rules` must re-check it before the February 2027 deadline** rather
than trusting this paragraph.

### Considered and not adopted

Recorded because they were discussed, so a later reader knows they were weighed:

* **A duress signal** — a second token or password that looks like a normal
  check-in but freezes the pipeline, or silently activates it. It is the only
  mechanism discussed that acts against an attacker who waits. It was **not
  decided**: it adds a second secret the owner must remember under duress, it
  fails badly if used by accident, and whether "freeze" or "silent activate" is
  the right behaviour is a product question in its own right. Logged as Q-031.
* **The heir quorum as the real defence.** Against a patient attacker, the
  delay is not the protection — the protection is that activation opens a page
  that still needs k shares from k different people (ADR 0015). The owner called
  late cancellation "interesante" and chose it; that choice does not replace the
  quorum, which remains the containment that actually bounds a false positive.

### Consequences

* Good, because every change here only ever **delays** activation. Nothing in
  this ADR can make the switch fire sooner than ADR 0016 would have, so it
  cannot create a false positive that 0016 did not already permit.
* Good, because a non-zero default protects owners who never read the setting,
  and the frequent scenario is the one the default covers.
* Good, because the two-channel-type minimum makes the common single point of
  failure — one mail account — impossible to configure.
* Good, because the notice through every channel plus the dashboard gives the
  owner a path back that does not depend on the channel which just failed.
* Bad, because **it does not stop the attacker the owner described.** A
  kidnapper who reads the configuration waits out the final grace period. The
  product must not be marketed as protecting against coercion; what it offers is
  a delay whose length the owner chooses.
* Bad, because the final grace notice goes to a phone or a mailbox the attacker
  may control, and tells them the switch is about to fire. The notice is kept
  content-free for exactly that reason, but it still confirms the system exists.
* Bad, because **SMS delivery becomes mandatory to run the instance**, and no
  SMS provider is implemented or even chosen (Q-014). Until one exists, an
  owner can only satisfy the minimum with the outbox provider, which delivers
  nothing. The two-channel rule therefore **blocks a usable MVP on an SMS
  provider**, which the mail-only design did not. That is a real cost of this
  decision and it moves an SMS implementation onto the critical path for
  10 Feb 2027.
* Bad, because a cancellation destroys any share the instance is holding for an
  incomplete unlock, and those heirs must be asked again. Retaining them would
  be worse: it would mean the instance holds recovery material for a living
  owner.
* Bad, because late cancellation does not undo what the instance has already
  seen. It stops a vault from opening; it does not unsee a share submitted
  before the check-in arrived.
* Bad, because the owner's reasoning for late cancellation rests on a window
  that ADR 0015 does not currently create (see 5). If unlock stays one sitting,
  late cancellation is still worth having — it covers the days between the
  heirs being notified and any of them acting — but it is a smaller thing than
  the owner pictured, and this ADR says so rather than quietly adopting the
  larger picture.
* Bad, because the margin from last check-in to activation grows by seven days
  by default, so an owner who dies is found seven days later than under 0016.

### Confirmation

Deterministic tests of the pure schedule under a pinned clock, each failing on
its own: `FinalGraceBegins` at the last step's expiry; `Activate` exactly
`finalGracePeriod` later and exactly once; a check-in inside the final grace
period restarting the cycle and emitting no activation; an undelivered cycle
emitting `RestartUndelivered` and never `FinalGraceBegins`; a `finalGracePeriod`
of `0s` reproducing ADR 0016's timing; downtime longer than the final grace
emitting both events in order on resume; and the generated margin property with
the new term.

Configuration tests that a mail-only pipeline and an SMS-only pipeline are both
rejected, that a mixed pipeline is accepted, and that an absent
`finalGracePeriod` reads as seven days — derived from `7 * 86400`, not compared
against a literal copied from the source.

Tests that the final-grace notice reaches every configured provider rather than
one, and that it contains no vault name, heir name or unlock link.

Tests that a check-in after activation and before any vault opened closes every
unlock address, that a vault already opened stays open across a later check-in,
and that no share the instance was holding for an incomplete unlock survives the
cancellation. Under ADR 0015's one-sitting unlock the last of these is a test
that there is nothing to hold; if accumulation is ever adopted it becomes a test
that what was held is gone.

## Pros and Cons of the Options

### N1. Through the channel that just failed

* Good, because it needs no new delivery path.
* Bad, because that channel is the one just demonstrated not to work. The
  notice most likely to matter is the one least likely to arrive.

### N2. Dashboard only

* Good, because it depends on no provider and tells nobody holding the owner
  anything.
* Bad, because an owner who does not know to look never looks. The dashboard is
  pull; the scenario needs push.

### C1. Cancel only until activation fires

* Good, because it is a single instant with no ambiguity, and no share is ever
  entered into an instance whose owner is alive.
* Bad, because it ends the owner's veto at the earliest possible moment, which
  is precisely when the heirs have only just been told and nothing has happened
  yet. It discards a window that costs little and saves the whole failure.

### C3. A duress signal

* Good, because it is the only option that acts against an attacker who waits.
* Bad, because it requires a second secret recalled correctly under duress, and
  because its failure mode — an owner who uses the wrong token by mistake — is
  either a frozen switch or an activation nobody intended. Not decided; Q-031.

## More Information

### What ADR 0016 keeps

Everything not named above: R1 relative restart, `frequency` and `reminders`
semantics, grace starting at a step's first accepted send, hand-over on expiry
and on undelivered, the confirmation-button check-in, the token rules, the
provider interface and the outbox, and what activation does to the vaults and
the heirs. This ADR changes four things and leaves the rest standing.

ADR 0016's assumption 5 ("a check-in after activation closes the unlock pages")
is **narrowed, not withdrawn**: it now has a stated end and a stated effect on
shares already entered.

### Open questions

* **Q-014** — which SMS provider. Decided today that SMS *is* a channel; which
  implementation is not decided, and clause 1 now makes it necessary rather than
  optional.
* **Q-030** — accept this ADR.
* **Q-031** — a duress signal: discussed, not decided.
* **Q-032** — whether unlock accumulates shares across sittings, which decides
  whether the window late cancellation was reasoned about exists. Depends on
  Q-008, ADR 0015 assumption 3.

Related: ADR 0005, ADR 0015, ADR 0016, ADR 0018.
