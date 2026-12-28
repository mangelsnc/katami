---
status: accepted
date: 2026-10-25
deciders: [mangel]
consulted: []
informed: []
---

# A final grace period, two distinct channel types, late cancellation, and a duress signal

Supersedes [ADR 0016](0016-check-in-pipeline-for-the-dead-mans-switch.md).
Accepted 2026-10-26 (Q-030). Clause 7.3 was **corrected the same day** by
[ADR 0024](0024-comparable-secrets-are-hashed.md): both PINs are stored as
Argon2id hashes and the owner sets them from the instance's settings page, not
in clear in the configuration file. Clause 7.5 records Q-033's answer.

Clause 5's end point -- a check-in cancels only until a vault opens, and an
opened vault stays open -- is corrected by
[ADR 0027](0027-an-opened-vault-does-not-stay-open.md), **accepted**
2026-11-27 (Q-056): an opened vault does not stay open, every unlock needs the
heirs' keys again, the instance keeps no record that a vault was opened, and a
check-in after activation closes every vault whenever it arrives. Clause 5 below
and its paragraph of `### Confirmation` are left as written, so the record of
what was decided first survives; where they disagree with ADR 0027, ADR 0027
governs.

## Context and Problem Statement

ADR 0016 is **accepted**, and its semantics are implemented: `schedule.rs`
computes the pipeline as a pure function, `pipeline.rs` validates the
configuration, and T-033 built activation. Three things about it changed on
2026-10-25, and a fourth that 0016 left open was settled:

* **SMS is a heartbeat channel beside email**, and a configuration must use at
  least **two distinct channel types**. Which flow to use is the owner's
  choice; failure of one channel hands over to the next, for as many as are
  configured.
* **A final grace period** after the last step, to cover a specific scenario:
  someone confines the owner until the heartbeats expire, denying them phone
  and computer access. The grace period gives them a configured window to
  escape the situation before the estate moves.
* **The final notice says plainly that the owner is now considered dead**, and
  that the grace period they configured has begun — the delayed opening of a
  bank vault, announced rather than silent.
* **Late cancellation holds until the vault is opened.**

Most of the first point is already ADR 0016: the ordered pipeline with
hand-over on failure *is* a channel activating the next one, and
`smsProviders` and `Channel::Sms` already exist with their own validation rule.
What is new there is a **minimum**: at least two channels, which 0016 does not
require — its only rule is that the pipeline is not empty, so a single mail step
validates today.

Clauses 6 and 7 were added after the first draft, on 2026-10-26: the numeric
SMS sender, which is a finding about Spanish regulation rather than a change to
0016, and the **duress signal**, decided after it had been recorded here as
discussed and not adopted. Clause 7 states it.

The other three are changes to what 0016 decided. A **final grace period after
the last step** contradicts 0016's "activation happens when the last step has
expired"; the final notice needs a delivery rule 0016 does not have; and late
cancellation until the vault opens narrows 0016's assumption 5, which says a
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
* **C3. A duress signal**: a code that appears to confirm life while freezing
  the instance, silently activating it, or alerting a third party

## Decision Outcome

Chosen: **N3** for the notice, **C2** for cancellation, a **minimum of two
distinct channel types**, a **final grace period defaulting to 7 days**, and
**C3, the duress signal** — decided on 2026-10-26, after the rest of this ADR
was written, as a PIN that both freezes the pipeline and alerts a third party
(clause 7).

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

### 7. A duress signal: a PIN that both freezes the pipeline and alerts a third party

Decided on 2026-10-26, after it had been recorded below as discussed and not
adopted. The decision has four parts:

* The signal does **both** of the two behaviours that were on the table:
  it **freezes** the pipeline **and alerts a third party**. An earlier reading
  of the decision as the alert alone was corrected once it was clear the
  freeze had not been agreed separately.
* The freeze **expires** after a configured duration rather than holding for
  ever.
* The third party is alerted so they can **act outside the system** — raise
  the alarm elsewhere. They get no power inside Eternia.
* The signal is a **PIN**, not a second link.

#### 7.1 What the signal does

Using the duress code does two things and only these two:

* **It freezes the pipeline.** No step sends, no hand-over happens, no
  `FinalGraceBegins`, no `Activate`. Nothing goes to any heir and no unlock
  address opens while the freeze is in force.
* **It alerts a third party**, a contact the owner configured for exactly this.
  That person is told that the owner has signalled duress, so they can act
  **outside Eternia**: telephone, family, the police.

It does **not** silently activate. Silent activation was the other behaviour on
the table and was not chosen: it would mean the heirs get recovery links while
the owner is standing next to the person who made them send, which is the one
situation in which the estate must not move.

A duress signal also **counts as a check-in for liveness purposes**: the owner
answered, so a frozen pipeline is not a pipeline running out. What it does not
do is start a fresh cycle, because the cycle is suspended rather than restarted
— see 7.3.

#### 7.2 The signal is a PIN on the confirmation page, not a second link

Every check-in notice carries one link, as it does today. Opening it shows the
confirmation page, which now asks for a code before its button will check
anybody in. One code confirms life. A different code signals duress.

The alternative was two links in every notice — one "I am fine", one "I am
being coerced". It was rejected for one reason: **an attacker who can see that
two options exist simply makes the owner use the safe one.** A single link with
a single field hides the existence of the choice from whoever is reading over
the owner's shoulder, and that is the whole mechanism.

Therefore:

* **The check-in page never mentions duress.** No second button, no "being
  coerced? use this code instead", no help text that hints at a second code, in
  either locale. Whoever configured the instance knows there is a second code;
  whoever is watching the screen must not learn it from the screen. The page's
  own copy is the attack surface here, so it is pinned: the strings are part of
  what a test checks, and adding a hint to them is a change a test has to
  fail on.
* **A wrong code and a duress code must be indistinguishable to an observer of
  the response.** The response to a duress code is **byte-identical** to the
  response to a correct confirmation — the same status, the same body — because
  the attacker is standing there watching the owner succeed. The response to a
  code that is neither is the ordinary rejection, which is what the owner would
  also see after a typo.
* **Both comparisons always run.** The request compares the offered code
  against the confirmation PIN *and* against the duress PIN, in constant time,
  with no short-circuit on the first match and no early return that depends on
  which matched. A duress signal that can be told from a confirmation by
  response time is not a duress signal.
* **Nothing about the duress path is logged on the owner's instance beyond
  what a confirmation logs.** The instance's log is readable by whoever holds
  the instance, and in this scenario that may be the attacker. The freeze
  itself is state and is therefore visible to a reader of the state file;
  that limit is stated in *Consequences* rather than claimed away.

**What the owner gets from this, and what it asks of them:**

What it gives the person under threat is a way to act while being watched. They
can comply — open the link, type a code, let the screen show success — and have
the pipeline stop and someone outside be told, with nothing on the screen or in
the response to show what they did. That is the point of the shape: the choice
exists and only they know it is there.

What it asks of them is to recall one code under pressure, and the honest limits
of that are these:

* The owner must **remember which code is which** at the moment it counts, years
  after setting it. If they reach for the ordinary one, they have confirmed life
  and the mechanism did not help; the design has no answer to that, and the
  settings page is where a code worth remembering gets chosen (ADR 0024).
* **A code entered by mistake is recoverable.** Signalling duress when nothing
  is wrong freezes a vault that should have been running — and the owner logs
  in, sees the freeze and the day it ends on the dashboard (7.6), and clears it
  with one check-in. The reverse mistake, confirming life under coercion, is
  not recoverable, and nothing here detects it.
* The PIN is a **second secret**, which is the objection that kept this out of
  the first draft. It stands, and what answers it is that the alternatives give
  the owner less: a second link hands the choice to whoever is watching, and no
  signal at all leaves them with nothing to do but comply.

#### 7.3 The freeze expires, and what "resumes" means

An indefinite freeze is exactly what a kidnapper wants: hold the owner until
they reach for the signal, let them use it, release them, and the vault never
opens. So the freeze has a duration.

* **`duressFreezePeriod`** — a duration beside `finalGracePeriod`.
  **Default: `30d`** when the field is absent. `0s` is **rejected**: a freeze
  that ends the instant it begins is a configuration that silently does
  nothing, and an owner who wants no freeze configures no duress PIN.
* The default is thirty days because the freeze has to outlast the situation it
  covers — a kidnapping, a coerced detention — and because it is the owner's
  recourse to check in normally the moment they are free, which cancels the
  freeze. A month of nothing happening costs the heirs a month; a week might
  expire while the owner is still held.
* **The state records `duress_since`**, an absolute instant like every other
  field, so the freeze is derived from a recorded instant and not from an
  elapsed span. Downtime does not extend it and a clock that runs backwards
  does not shorten it.

**What resumes.** When `duress_since + duressFreezePeriod` passes with no
check-in, the pipeline **re-enters the final grace period** — it emits
`FinalGraceBegins` at that instant and activates one `finalGracePeriod` later,
exactly as clause 2 describes.

The two alternatives were considered and rejected:

* **Restart from step 1.** It is the wrong shape. A restart would send the
  owner a fresh check-in link and wait a full cycle before even approaching
  activation, which hands the attacker the whole margin again on top of the
  freeze they just waited out. It also sends notices to a phone the attacker
  may still hold, announcing that the freeze has ended.
* **Activate immediately.** It takes away the last chance for an owner who was
  released on the day the freeze ran out, and who would have answered a
  notice. The final grace period exists for exactly that person; skipping it
  for a duress case means the signal that was meant to help them removes the
  safeguard they would otherwise have had.

Re-entering the final grace is the only resumption that **adds** margin without
re-arming the whole pipeline: the owner who signalled duress gets the freeze
*and then* the final grace, and the notices of clause 3 reach them at a moment
when they may have been released. The guaranteed margin from a duress signal
to activation is therefore `duressFreezePeriod + finalGracePeriod`, and nothing
can shorten it.

**A check-in cancels the freeze.** A normal confirmation at any instant during
the freeze clears `duress_since` and starts a fresh cycle from the first step,
exactly as a check-in during any other phase does. A **second duress signal**
during a freeze resets `duress_since` to the new instant and re-alerts the
third party: an owner still held, reached again on a later notice, has their
clock extended rather than ignored.

#### 7.4 How it composes with the final grace and with the undelivered safeguard

* **A duress signal during the final grace period is the expected case.** That
  is when the owner knows the clock is running, because clause 3 has just told
  them so through every channel. It freezes: `final_grace_since` is cleared and
  `duress_since` is recorded. When the freeze expires, the final grace is
  entered afresh and runs its full length again — the owner does not resume a
  final grace period that is nearly over.
* **A frozen pipeline sends nothing, so it cannot be undelivered.** The
  reached-at-least-once condition of clause 4 is about a cycle's sends; a
  freeze has none. On resumption the pipeline enters the final grace directly,
  which means clause 4's condition is **not re-evaluated** at that point: it was
  satisfied by the cycle that led to the duress signal, or the signal was given
  during a cycle that was still running normally. A freeze is the owner's own
  answer, which is stronger evidence of reachability than any provider's
  acceptance, so requiring a delivered send on top of it would be requiring less
  proof of more.
* **The duress PIN is only accepted where the confirmation PIN is**, which is
  the token link's confirmation page and the dashboard check-in. It is not a
  login, it is not a second password, and it opens nothing.

#### 7.5 The third party can raise the alarm and nothing else

**The owner configures the contact and the channel that reaches them**, from the
instance's settings page (ADR 0024). Decided 2026-10-26: the owner of the
vault and of the dead man's switch configures it, so the contact is one more
field of the owner's
configuration, an address or a number with the channel it belongs to, and not a
provider interface of its own. The alert goes out through the configured
providers of that channel, exactly as clause 3's final-grace notice fans out.
That answers Q-033 with its option (a).

The contact is told **only when the duress signal is used**. They receive no
routine check-in notice, no final-grace notice, nothing.

This was chosen over routine notices, on an argument worth recording: a
notary who receives mail from the instance every month for ten years will not
read the one that matters. A channel that is silent until it is not is a
channel somebody reads.

**The cost of that choice, which this ADR states rather than discovers later: a
single unexpected message says everything.** Anyone with sight of that
channel — the contact's inbox, their phone, their office — learns that the
owner signalled duress, because that is the only thing the channel ever
carries. The message's content cannot hide it; its arrival is the signal. This
is the mirror of clause 3's thin notice and cannot be fixed the same way.

**The contact gets no power inside Eternia.** No account, no session, no
unfreeze, no extension, no cancellation, no view of the vaults, the heirs or
the configuration. This is deliberate and it is not an omission to be filled in
later:

* A lever makes its holder a target. A contact who can unfreeze is a second
  person to coerce, and one who is easier to coerce than the owner because they
  have less at stake.
* A lever puts someone else's judgement over the owner's estate. The owner
  chose the quorum and the delays; a third party who can release or extend them
  is an operator the trust model (ADR 0018) does not have.

What the contact is told is thin for the same reason clause 3's notice is thin:
that the owner of an Eternia instance has signalled they are under duress, and
who the owner is. **No vault name, no heir name, no unlock link, no share, and
no statement of how long the freeze lasts** — the last of those because the
message may be read by the person holding the owner, who would otherwise learn
exactly how long to keep holding them.

#### 7.6 What the dashboard shows, and what the heirs see

**The dashboard shows the freeze, including when it ends.** Clause 3 put the
final-grace notice on the dashboard because the dashboard depends on no
provider and hands nothing to anyone not already logged in. The same reasoning
applies here and is not weakened by the owner having entered this state
deliberately: the dashboard is behind the owner's login, and an attacker who
has the owner's password and session does not need the dashboard to learn
about a freeze — they can read the state file, and the freeze is already
visible in the pipeline doing nothing.

What the dashboard must do is let the owner **see and end** the state they are
in: that the pipeline is frozen, the instant the freeze ends, and the check-in
button that clears it. An owner who used the code by mistake, or who has been
released, needs one place that tells them where they stand. Hiding it would
mean a pipeline that visibly sends nothing with no explanation anywhere, which
is worse for the honest case and no better for the hostile one.

**The heirs see nothing.** No message is sent to any heir when a duress signal
is given, when the freeze expires into the final grace period, or when a freeze
is cancelled — exactly as clause 5 decides for a cancellation. Heirs are told
once, at activation, and nothing before it. An heir who opens a link during a
freeze sees what they would see for an unknown vault id.

#### 7.7 Where the PIN lives, and `validate()`

> **Corrected 2026-10-26 by [ADR 0024](0024-comparable-secrets-are-hashed.md).**
> This clause originally decided that both PINs were stored **in clear** in the
> configuration file. The owner overruled it the same day and the correction is
> applied below. The wrong reasoning is kept, marked as wrong, because the
> distinction it missed will be missed again.

The duress PIN and the confirmation PIN are **two separate secrets**:

* **`checkInPin`** — the code that confirms life. Optional: when it is absent,
  the confirmation page has no code field and the button checks in on its own,
  which is ADR 0016's behaviour and stays the default.
* **`duressPin`** — the code that freezes and alerts.

They are two values and not one secret with two readings, because "the code
that confirms" and "the code that signals duress" are two different strings by
construction; there is no single secret of which they are both derivations
that would not require deriving one from the other and thereby leaking it.

**Both are stored as Argon2id hashes, and the owner sets them from the
instance's settings page.** The parameters are the ones `crates/core` already
uses and verifies against RFC 9106 (ADR 0004): `m=65536, t=3, p=4`, each value
with its own salt. The plaintext exists only inside the request that sets it and
inside the request that offers it for comparison; the instance holds no
plaintext of either PIN at rest, ever. A plaintext `checkInPin` or `duressPin`
in the configuration file is **rejected at start**. Where the hash is persisted,
why it is not the configuration file, and what the settings page may and may not
show, are ADR 0024's.

**What this clause said before, and why it was wrong.** It said: the
configuration file already holds the owner's password and the providers'
credentials unhashed, for a reason that applies unchanged — whoever can read
that file already holds the instance — so hashing the PINs in a file whose next
field is a replayable provider credential would buy nothing and would read as a
protection the design does not have.

That conflated two kinds of secret. **A provider credential is replayed**: the
instance must present it verbatim to Resend or to an SMTP server, unattended, so
the original is structurally required and hashing it is impossible. **A PIN is
compared**: the instance never has to reproduce it, only answer whether what
somebody typed matches, and a one-way function answers that exactly as well.
That the replayable credentials cannot be helped is an argument about the
replayable credentials and about nothing else.

What the correction concretely buys: whoever obtains a copy of the file — a
mislaid backup, an old disk, a hosting panel — does not obtain the owner's
password or their duress PIN. They can still send mail as the instance; they
cannot log in and they cannot freeze a vault.

**And a cleartext `duressPin` defeated clause 7.2 above.** The whole design
there is that the signal is indistinguishable, so that a person reading over the
owner's shoulder cannot learn a second code exists. A cleartext PIN in a file
told any reader of that file both **that the owner holds the card and what the
card is** — enough to type it, and enough to make the owner's silence about it
the thing they demand. The hash closes the value. It does not hide that a PIN is
configured, which ADR 0024 states as the part this does not fix.

What the PINs get on top of the hash is the hardening of [`CheckInToken`],
retargeted at the **offered plaintext** rather than at a stored secret, since
there is no longer a stored secret to protect:

* a type whose characters are **private to its own module**, so a
  variable-time comparison or a log line written elsewhere does not compile —
  the pattern `crates/server/src/check_in_token.rs` already establishes;
* **constant-time comparison** through `subtle::ConstantTimeEq`, which the
  Argon2id verification does not make redundant: it is what the `equalPins`
  rule below and clause 7.2's indistinguishability rest on;
* `Debug` that **prints a redaction**, so no `{req:?}` puts a PIN in a log;
* **zeroized on drop**, for the plaintext a person typed. Zeroizing the stored
  hash is not claimed to protect anything: the file it came from is still on the
  disk.

**Clause 7.2's byte-identical response grows one obligation under hashing:**
both verifications are Argon2id, both cost the same tens of milliseconds, and
**both must run** on every offered code with no short-circuit. A confirmation
that verifies one hash and a duress code that verifies two are told apart by a
stopwatch. That also means a check-in attempt costs about 128 MiB, so the
throttle must admit the request before any hash is computed — ADR 0024 puts the
measurement of that on T-069.

The length is the owner's, with a floor: a PIN shorter than four characters is
rejected, because the throttle (`crates/server/src/throttle.rs`) bounds guessing
on the login and the check-in path has its own rate limit, but neither makes a
one-character code worth having. Argon2id raises the cost of guessing a PIN
offline from a leaked file to the point where a short numeric code is the
binding limit rather than the hash, which is why the floor stays and why this
ADR still claims nothing stronger than a human-memorable secret.

**`validate()` gains three rejections**, checked after the existing per-step
rules and after `SingleChannelType`:

* **`DuressWithoutContact`** — `duressPin` is set and no third-party contact is
  configured. A duress signal that freezes and alerts nobody is half the
  decision, and the half that was chosen for being the one that acts.
* **`DuressWithoutCheckInPin`** — `duressPin` is set and `checkInPin` is not.
  Without a confirmation code there is no field on the page to type either code
  into, and the duress code would be the *only* code — which means the page
  would have to ask for it, which is the one thing clause 7.2 forbids.
* **`ZeroDuressFreezePeriod`** — `duressFreezePeriod` is `0s`. See 7.3.

A `checkInPin` with no `duressPin` is **valid**: an owner may want a code on the
confirmation page without a duress signal, and nothing about that is
incoherent.

**`equalPins` is also rejected**: a `duressPin` equal to the `checkInPin` is a
configuration in which the duress signal can never be given, because the
confirmation comparison would match first and the page would confirm life. The
comparison is in constant time, so this rejection is made at the moment a PIN is
set and not at request time, where distinguishing them would be the leak itself.

Under ADR 0024 the two stored values are salted hashes, so **they cannot be
compared as strings**: two equal PINs hash to two different encodings. The rule
is therefore checked where the plaintext exists — in the settings request that
sets one of them, against the other's stored hash. Setting a `duressPin` that
verifies against the stored `checkInPin`, or the reverse, is refused there.
This is the one place where the hashing makes a validation rule harder rather
than easier, and refusing at request time is still right: discovering at
check-in that the two codes coincide means discovering it by watching which one
wins.

### Considered and not adopted

Recorded because they were discussed, so a later reader knows they were weighed:

* **Silent activation as the duress behaviour** — a code that reports success
  to whoever is watching while firing the switch at once. It was on the table
  with the freeze and the third-party alert, and only the latter two were
  chosen (clause 7.1): sending the heirs their recovery links while the owner
  stands beside the person who made them send is the one outcome the estate
  must not have.
* **Two links in every check-in notice**, one safe and one duress, instead of a
  code. Rejected in clause 7.2: an attacker who can see two options makes the
  owner use the safe one.
* **Letting the third party unfreeze or extend the freeze.** Rejected in
  clause 7.5: a lever makes its holder a target, and puts someone else's
  judgement over the owner's estate.
* **A freeze with no expiry.** Rejected in clause 7.3: an indefinite freeze is
  the kidnapper's own goal — hold the owner until they signal, then release
  them.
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
* Good, because the final grace period is **time the owner chooses for
  themselves**: whatever span they judge they would need to get free, get to a
  phone and answer, they configure, and the switch cannot fire inside it.
* Bad, because the delay **is** the whole of what the final grace period
  contributes, and a span is not a barrier: an attacker who holds the owner past
  the end of it reaches activation. The documentation must describe it as a
  window the owner sets to escape through, never as protection against coercion.
* Good, because the notice reaches the owner wherever they are, through every
  channel at once, at the one moment when knowing the clock has started is worth
  something to them.
* Bad, because the same notice reaches a phone or a mailbox the attacker may
  control, and tells them the switch is about to fire. Keeping it content-free
  is what bounds that, and it does not hide that the system exists.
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
* Good, because the duress signal is the one mechanism here that **changes the
  outcome rather than the timing** against an attacker who is willing to wait:
  it stops the pipeline and it puts a person outside the system on notice.
* Bad, because it asks the owner to remember a **second secret under duress**,
  years after setting it. If they reach for the wrong code the mechanism gives
  them nothing, and the design has no answer to that. What it can do is let them
  choose and change the code easily enough to pick one they will not forget
  (ADR 0024).
* Good, because the mistake that costs the owner most — signalling duress when
  nothing is wrong — is the **recoverable** one: the dashboard names the freeze
  and the day it ends, and one check-in clears it. An owner who never looks
  loses a month of the switch running; nothing is destroyed and no heir is
  affected.
* Bad, because the mirror error is unrecoverable: an owner who, under pressure,
  enters the **ordinary** code confirms life where there is none, and nothing
  here detects that.
* Bad, because the third-party channel is **silent until it is not**, so a
  single unexpected message on it tells anyone with sight of that inbox that the
  owner signalled duress. That is the price of the choice that the contact reads
  the one message that matters, and it cannot be mitigated by thinning the
  content: the arrival is the signal.
* Bad, because the freeze is **state on the instance**, so whoever holds the
  instance — including an attacker who has coerced the owner's login — can read
  that a duress signal was given. The signal hides from a person watching the
  owner's screen (clause 7.2), not from a person holding the owner's server.
* Good, because a duress signal guarantees the owner
  `duressFreezePeriod + finalGracePeriod` — thirty-seven days by default — in
  which nothing can open, and nothing the attacker does shortens it. It also
  puts a person outside the system on notice on the day it is given, which is
  the one thing here that can bring help rather than buy time.
* Bad, because the freeze **expires**, so an attacker who keeps the owner past
  both spans reaches the activation. The signal must be described as what it is:
  more than a month of the owner's own, plus somebody told — not a state that
  holds indefinitely.
* Bad, because **two more secrets** enter the owner's configuration, and a
  `checkInPin` makes every ordinary check-in a two-step action. The validation
  rules of clause 7.7 keep a half-configured duress signal from existing, but
  they cannot keep an owner from setting a PIN they will forget.
* Good, because neither PIN is stored in clear (ADR 0024), so a leaked backup of
  the instance does not hand an attacker the owner's duress code — which would
  have handed them clause 7.2's whole mechanism.
* Bad, because a leaked backup still shows **that** a duress PIN is configured,
  even though not what it is. Hiding its existence is a different problem and
  ADR 0024 does not solve it.
* Bad, because the third-party alert needs a delivery path, and the provider
  question (Q-014) is still open. Until a provider exists the contact is
  alerted only through the outbox, which delivers nothing.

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

Deterministic tests of the duress signal, each failing on its own: a duress
code recorded as `duress_since` and emitting no step event, no
`FinalGraceBegins` and no `Activate` for the whole freeze; `FinalGraceBegins`
emitted at `duress_since + duressFreezePeriod` and `Activate` one
`finalGracePeriod` after that, both derived in the test from the configuration;
a duress signal **during** the final grace period clearing `final_grace_since`
and the final grace running its **full** length again on resumption rather than
its remainder; a normal check-in during a freeze clearing it and starting a
fresh cycle; a second duress signal during a freeze moving `duress_since`
forward; and downtime longer than the freeze emitting the resumption events in
order rather than skipping to activation.

Tests that the confirmation page's response to a duress code is
**byte-identical** to its response to a correct confirmation — same status,
same headers that vary with the outcome, same body — and that its response to
an unrecognised code is the ordinary rejection. A test that both comparisons
run on every request whatever the offered code is, so neither the duress nor
the confirmation branch can be told from the other by work done. A test that
neither locale catalogue nor any page the check-in link serves contains a
string that mentions coercion, duress or a second code, pinned as literals so a
change has to fail rather than be judged.

Tests that a PIN never leaves its type: `Debug` of the whole configuration
contains neither PIN's characters, and the comparison is reachable only through
the constant-time route, held the way `check_in_token.rs` holds the same
property.

Tests that the third party is told on a duress signal and on nothing else — not
on a check-in, a hand-over, a reminder, a final grace, a cancellation or an
activation — and that the message carries no vault name, no heir name, no
unlock link and no statement of the freeze's length, checked against the real
values a vault creation and the configuration return rather than against
invented strings.

Tests that no heir is told anything on a duress signal, on a freeze expiring or
on a freeze being cancelled.

Configuration tests that a `duressPin` without a third-party contact is
rejected, that a `duressPin` without a `checkInPin` is rejected, that a
`duressPin` equal to the `checkInPin` is rejected, that a
`duressFreezePeriod` of `0s` is rejected, that a `checkInPin` alone is
accepted, and that an absent `duressFreezePeriod` reads as thirty days —
derived from `30 * 86400`, not compared against a literal copied from the
source.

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
* Good, because the alert reaches somebody who can act outside the system,
  which is the only kind of help a frozen vault cannot give.
* Bad, because it requires a second secret recalled correctly under duress.
  That objection was not answered by the decision; clause 7.2 states it as a
  standing cost.
* Bad, because a code used by mistake freezes a switch that should have been
  running. Bounded by the freeze expiring and by the dashboard showing it
  (clauses 7.3 and 7.6), not removed.
* Chosen, as freeze **and** third-party alert, on 2026-10-26. Silent activation
  was rejected; see *Considered and not adopted*.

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

* **Q-014** — which SMS provider. **Answered 2026-11-03: seven.io.** Clause 1
  makes an SMS step necessary rather than optional, so until this landed the
  two-channel-type minimum could only be met by the outbox provider, which
  delivers nothing. With mail (Resend and generic SMTP, decided 2026-10-25) and
  seven.io for SMS, an instance can satisfy clause 1 with providers that
  actually deliver. T-063 implements it and is now unblocked. What the vendor
  learns is the same accounting the mail providers carry: seven.io sees the
  owner's phone number and the timing of every check-in, and therefore learns
  when the switch is approaching activation. T-063 criterion 6 requires
  `README.md` to say so.
* **Q-030** — accept this ADR.
* **Q-031** — a duress signal: **answered 2026-10-26**, and the answer is
  clause 7. A third-party contact channel is needed to deliver its alert, and
  which channel that is sits under Q-014 with the rest of the delivery
  question.
* **Q-032** — whether unlock accumulates shares across sittings, which decides
  whether the window late cancellation was reasoned about exists. Depends on
  Q-008, ADR 0015 assumption 3.
  **Answered 2026-11-27, with Q-008: one sitting**, as section 5 records.

Related: ADR 0005, ADR 0015, ADR 0016, ADR 0018.
