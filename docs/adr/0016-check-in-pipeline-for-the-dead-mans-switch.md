---
status: superseded by 0023
date: 2026-10-18
deciders: [mangel]
consulted: []
informed: []
---

# Check-in pipeline for the dead man's switch

Supersedes [ADR 0005](0005-two-activation-mechanisms.md). **Superseded in turn
by [ADR 0023](0023-final-grace-period-and-channel-diversity.md)** (accepted
2026-10-26): exhausting the last step is no longer activation. This ADR stays
the record of the pipeline's base semantics, which 0023 keeps except where it
says otherwise.

## Context and Problem Statement

The owner's "Dead man switch" card describes a check-in loop: the owner's own
email and phone, a set of mail and SMS providers, and an ordered notification
pipeline whose steps each name a provider, a frequency, a grace period and a
list of reminders. The owner has since described how it works (2026-10-18,
verbatim):

> "It sends a link to the user periodically. The user has to click that link
> during the grace period to verify he is still alive. If the link is not
> clicked in the grace period, goes to the next notification provider, just in
> case the user has lost access to the first system. Only when all options have
> failed, we send the email to the heirs."
>
> "It is send periodically using the configured frequency configured."
>
> "We have not decided the SMS/mail providers, we will add multiple options in
> the future."

ADR 0005 put the timer in signed renewals checked by each custodian's own
client, precisely because an offline core could not run a clock. Under ADR 0018
there is no custodian client and the owner's instance is always on, so the
timer moves to the instance. ADR 0005's two mechanisms are replaced by this
one. This ADR fixes the semantics precisely enough to test, because a timing
error here is a false positive: the heirs told to unlock while the owner is
alive.

## Decision Drivers

* The owner's description above
* ADR 0005's finding still stands as a fact, though its mechanisms do not: **a
  false positive is the worst failure of the product**
* A link click is weak evidence: mail security gateways open links on their
  own, and a message in spam is never clicked
* ADR 0015: activation opens the unlock pages and nothing else; recovery still
  needs k shares
* Providers are not chosen yet, and several are planned

## Considered Options

For when the next check-in request goes out after the owner clicks:

* **R1. Relative**: the cycle restarts from the check-in. The next request is
  one `frequency` after the click.
* **R2. Fixed**: requests go out on a fixed grid (every `frequency` from the
  instance's start), whenever the owner last clicked.

## Decision Outcome

Chosen option: **R1**, because it makes the safety margin a number the owner
configures directly. Under R1, activation can never happen sooner than
`frequency` of the first step plus the sum of every step's grace period after
the owner's last check-in, whatever the calendar. Under R2 that margin depends
on where the click fell in the grid, and two cycles can overlap when the grace
periods add up to more than the frequency, which then needs its own rule. R1 is
the planner's reading of "periodically using the configured frequency" and is
listed under *Assumptions*.

### Configuration

The card's shape, in the instance's configuration file, beside the login of
ADR 0015:

* `email`, `phoneNumber`: the owner's own addresses
* `mailProviders`, `smsProviders`: each with an `id`, a `type` naming the
  implementation, and that implementation's settings, including the owner's own
  credentials
* `notificationPipeline`: steps with `order`, `provider` (a declared id),
  `frequency`, `gracePeriod` and `reminders` (a list of offsets)
* `language`: `en` or `es`, for every message the instance sends

Durations are written as a number and a unit (`s`, `m`, `h`, `d`). A
configuration that cannot mean anything is rejected when the instance starts,
not years later: an empty pipeline, two steps with one order, an undeclared
provider, a zero grace period, a frequency of zero, a reminder at or beyond its
step's grace period, a mail step with no owner email, an SMS step with no owner
phone.

### Semantics

* **The active step sends the check-in link through its provider every
  `frequency`.** At rest the first step is active. After a check-in, the first
  step's next request is one `frequency` away (R1). A step that becomes active
  by hand-over sends at once.
* **A step's grace period starts at its first send the provider accepted.**
  While it runs, the step keeps re-sending every `frequency`, and at each offset
  in `reminders`, counted back from the end of the grace period, it sends an
  "expires soon" message through the same provider.
* **When the grace period ends with no check-in, the next step by `order`
  becomes active.** That is "goes to the next notification provider".
* **A provider that does not accept a send is retried every `frequency`.** If a
  step has had no accepted send one full `gracePeriod` after it became active,
  it hands over to the next step, marked *undelivered*.
* **Activation** happens when the last step has expired or been undelivered,
  **and at least one step of the cycle had a send accepted**. If every step was
  undelivered, the owner was never reached: the instance does not activate,
  starts again from the first step, and shows the failure on the owner's
  dashboard. This accepts a delayed activation rather than declaring someone
  dead whom the instance never managed to contact.
* **Time the instance was down is not forgiven, but it cannot skip steps.** On
  start it resumes from its stored state. A grace period that ended while it was
  down hands over on start, and the next step must still make its own accepted
  send and wait its own full grace period.

### The check-in

* Each request carries a link with a fresh random token of at least 128 bits,
  valid for the current cycle only. A check-in ends the cycle, and every earlier
  token stops working.
* **Opening the link does not check in.** It shows a page with one button, and
  only that button's POST counts. A gateway that pre-fetches links therefore
  cannot check in on the owner's behalf. To the owner this is one extra click.
* The owner, logged in, can also check in from the dashboard.
* A check-in after activation closes the unlock pages again. Heirs already
  notified are not told; an unlock already completed cannot be undone.

### Activation

* Every vault's unlock page opens (ADR 0015).
* Every heir of every vault receives an email with that vault's unlock link,
  through the mail providers in their configured order, falling back to the next
  on failure. That is "we send the email to the heirs".
* The notice carries no share, no key material and no document. The link alone
  opens nothing: unlock still needs k shares.

### Providers

* A provider is an implementation behind one interface: it is given a
  recipient and a message, and answers *accepted* or *failed*. The pipeline
  never depends on which implementation answered.
* **No mail or SMS provider is chosen.** Several are planned and each one is a
  separate addition. Until one exists, the instance ships an **outbox**
  provider that writes each message to a file in the data directory. It is for
  development, tests and demonstration, and the documentation says it delivers
  nothing.
* Credentials live in the owner's configuration file and are never written to
  logs or debug output.

### Consequences

* Good, because every element of the owner's description exists: periodic
  links, a grace period per step, fall-through to the next provider, and an
  email to the heirs only when every step has failed.
* Good, because a false positive alone discloses nothing. Activation opens a
  page that still needs k shares; it takes k heirs acting on a wrong notice to
  disclose anything. That is the containment ADR 0005's quorum provided, kept.
* Good, because the safety margin is one configured number, and a link scanner,
  a provider outage or downtime of the instance cannot shorten it.
* Bad, because the instance alone decides when the owner is gone. Whoever
  controls it can activate early or suppress activation (ADR 0018).
* Bad, because ADR 0005's enforced delay and veto window after a recovery
  request no longer exist as separate safeguards. The pipeline is the delay,
  and a check-in is the veto, up to the moment an unlock completes.
* Bad, because providers learn metadata: the owner's addresses and the rhythm
  of their check-ins, and at activation the heirs' addresses and the unlock
  links. Choosing a provider is choosing who learns this.
* Bad, because the safeguard against undelivered pipelines means an owner whose
  every provider is broken when they die is never declared gone until someone
  fixes the configuration. That is the deliberate trade.
* Bad, because an owner who misses every request through ordinary life (a long
  trip, a hospital stay) longer than the margin triggers activation. The margin
  must be chosen for the longest absence the owner expects, and the interface
  must say so.

### Confirmation

Deterministic tests of a pure schedule under a pinned clock: first request one
frequency after a check-in; re-sends; reminders; hand-over at grace expiry;
hand-over of an undelivered step; activation exactly once after the last step;
no activation when every step was undelivered; reset on check-in. And tests
that a GET on the check-in link does not check in, that a used or superseded
token does not either, and that the heirs' notice contains no share material.

## Pros and Cons of the Options

### R2. Fixed schedule

* Good, because it is the most literal reading of "periodically", and the owner
  knows the calendar dates in advance.
* Bad, because the margin since the last check-in varies with when the click
  fell, and overlapping cycles need an extra rule.

## More Information

### Assumptions for the owner to confirm

Indexed in `docs/tasks/OPEN-QUESTIONS.md` as Q-009 to Q-014.

1. **The cycle restarts from the click (R1).** The next request goes out one
   first-step `frequency` after the last check-in.
2. **`frequency` means "how often the active step sends"**, for every step:
   for the first step it is also the interval between cycles. **`reminders` are
   offsets before the end of the grace period.**
3. **Opening the link shows a confirmation button**, and only pressing it
   counts.
4. **An undelivered pipeline does not activate.** If no provider accepted a
   single message in the cycle, the heirs are not notified.
5. **A check-in after activation closes the unlock pages** again.

Still open, and not decided here: which mail and SMS providers to support first.

Related: ADR 0005, ADR 0015, ADR 0018.
