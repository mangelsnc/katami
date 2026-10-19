---
status: superseded by 0016
date: 2026-09-09
deciders: [mangel]
---

# Two recovery activation mechanisms

> **Supersession pending (2026-10-18).** The owner decided on 2026-10-18 that
> the owner's own instance runs the dead man's switch through periodic check-in
> links. Custodian-held renewals have no client to run in. [ADR
> 0016](0016-check-in-pipeline-for-the-dead-mans-switch.md) (proposed)
> supersedes this decision. This status changes to `superseded by 0016` when ADR
> 0016 is accepted; until then the text below is kept as written and no longer
> describes the direction of the project.

## Context and Problem Statement

A recovery has to be enabled somehow. The obvious design is a server-backed
*dead man's switch*: the holder checks in periodically by email, push, SMS and
phone call, escalating to emergency contacts if they stop. A core that must
work without a network cannot sustain that. We have to decide how a recovery
gets enabled.

The **false positive** — a recovery activating while the holder is alive and
well — is the catastrophic, existential risk of this product. Every option is
measured against it.

## Decision Drivers

* With no infrastructure, nothing can "wake up on its own" if the holder stops
  opening the app. This is not a rule imposed from outside: it is the
  consequence of choosing a core that works without a network (ADR 0007)
* SMS, IVR and push require provider contracts and recurring cost, so they
  cannot be a requirement of the basic mode. They are available to whoever
  self-hosts the optional companion with their own credentials (ADR 0008)
* **Both** mechanisms must exist, selectable by the user
* A false positive reveals secrets: it is the worst possible failure of the
  product

## Considered Options

* Custodians as the clock only (no timer)
* Inactivity-based DMS only
* Both, selectable per package

## Decision Outcome

Chosen option: **both, selectable per package**, sharing three common
safeguards that are what actually makes the tool safe:

1. **Quorum**: k of n custodians must concur
2. **Cryptographically enforced delay** between request and reconstruction
3. **Veto window**: the holder cancels from any device holding their key

**Mechanism A — Custodians as the clock (default).** There is no timer.
Recovery is initiated by the custodians; the safeguards do the rest.

**Mechanism B — Minimal DMS, with the timer held by the custodians.** The
holder issues signed renewals with a limited validity period and distributes
them. Each custodian's client checks on opening whether its own renewal has
expired; if it has, that custodian becomes eligible to initiate recovery. The
timer lives neither on the holder's machine nor in a central service, because
the core must work without a network and neither of those could wake up on its
own.

If the user self-hosts the optional companion (ADR 0008), renewals and notices
travel through it, and **multichannel escalation** becomes available: notice by
email, SMS and phone call, escalating to emergency contacts, using the user's
own provider credentials.

Without the companion, the mechanism works the same way but distribution and
notification are manual: the application produces what needs to be sent and the
user delivers it. The manual path is not a degraded version, it is the primary
path (ADR 0008).

### Consequences

* Good, because mechanism A eliminates the false positive entirely: nobody
  gets declared dead by an email landing in spam.
* Good, because in B an **expired validity period reveals nothing on its own**:
  it still requires quorum, delay and veto. A long trip or a hospital stay does
  not leak the secret.
* Good, because it turns the absence of a server into a security property:
  there is nothing to seize, buy or coerce.
* Bad, because the multichannel DMS reintroduces the false-positive risk that
  mechanism A eliminated. The three safeguards contain it: a missed
  notification reveals nothing without quorum, delay and veto.
* Bad, because B **requires the holder to keep renewing**, which is exactly the
  burden A removes. It is a trade, not an improvement: hence it is optional and
  A is the default. Onboarding must say so.
* Bad, because these are two paths to maintain and test within ~200 h. B reuses
  A's quorum, delay and veto; if time gets tight, B is cut back to its minimal
  form before A is touched.

### Confirmation

Tests covering: a valid renewal does not enable recovery; an expired one
enables it but reveals nothing without quorum and delay; a travel pause extends
the validity period; custodian clocks drifting out of sync neither break nor
bring forward the check.

## More Information

Still to design: the format and distribution of the signed renewals, and the
behaviour when custodians disagree about whether a renewal is still valid. It
is the most delicate design piece in the project.
