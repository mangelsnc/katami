---
status: superseded by 0018
date: 2026-09-09
deciders: [mangel]
---

# Offline-capable core, no trusted operator

> **Supersession pending (2026-10-18).** The owner decided on 2026-10-18 that
> Eternia is a self-hosted web application and called this ADR deprecated.
> "Works without a network" and "no trusted operator" no longer describe the
> project. ADR 0018 states what replaces them and what still holds. [ADR
> 0018](0018-self-hosted-web-application.md) (proposed) supersedes this
> decision. This status changes to `superseded by 0018` when ADR 0018 is
> accepted; until then the text below is kept as written and no longer describes
> the direction of the project.

## Context and Problem Statement

A tool that holds secrets in custody can be built many ways, from a fully
managed service — server, accounts, subscriptions, one share held by the
company, notarial escrow — to something that never touches a network. For
#cryptograFREE we have to decide which architecture the tool has and, above
all, **what stays out**, because whatever we submit becomes public
irrevocably.

> **Correction (2026-09-09).** The first version of this ADR claimed that the
> contest rules prohibited using servers. **That is false.** The rules mention
> no restriction whatsoever on servers or network infrastructure; in fact
> "network", "distributed networks" and "Internet" are three of the eleven
> valid categories, and several of the 16 suggested ideas require
> infrastructure. The restriction was invented while laying out the options for
> the *dead man's switch*, not inherited as a requirement.
>
> What does still stand is the design argument, and that is what holds this
> decision up now.

## Decision Drivers

* Rule 1: irrevocable publication, with a permanent RootedCON mirror
* Criterion 1 (impact on privacy and anonymity) carries the most weight
* Criterion 4 rewards category coverage and end-to-end character, and
  "network" and "Internet" are scoring categories
* A contest project with no revenue cannot sustain infrastructure indefinitely
* SMS, IVR and push require provider contracts and recurring cost: they cannot
  be a requirement of the basic mode, though they can be an option for whoever
  self-hosts the companion (ADR 0008)

## Considered Options

* Pure offline: no network at all
* **Mandatory local core + optional self-hostable zero-knowledge relay**
* Managed service with a mandatory first-party server

## Decision Outcome

Chosen option: **a mandatory local core, plus an optional, self-hostable relay
that cannot read anything** (detailed in ADR 0008).

The principle we keep is not "no server", it is **no trusted operator**: no
component of the architecture may be able to read the user's secrets, nor be a
single point whose seizure or shutdown breaks the tool. A relay that only moves
encrypted blobs satisfies that.

The tool must work **completely and correctly without a network**. The relay
adds convenience (share distribution, renewal notices), not capability.

**The project is fully open source.** Everything that fits local-first or
self-hosted operation is published, with no component held back for commercial
reasons.

**Out of scope**: accounts and login, subscriptions and payments, a share held
by a third party, notarial escrow, a B2B portal, SSO/SAML, blockchain
anchoring, and human death verification performed as a service.

The line is not what is commercially valuable, it is **what cannot exist
without a permanently operated organisation behind it**. A feature that only
works while a company keeps paying for it cannot be part of a tool meant to
outlive its author, and it would reintroduce the trusted operator this ADR
removes. Nothing is excluded to reserve it for a product.

**SMS, IVR and push are not out**: they cannot be a requirement of the basic
mode, but they are available to whoever self-hosts the optional companion with
their own credentials (ADR 0008). The difference is who pays and who operates:
the user, not the author.

### Consequences

* Good, because it maximises criterion 1: there is no operator who can see
  anything, with or without the relay.
* Good, because the offline mode eliminates automatic false positives: there is
  no infrastructure deciding on its own that somebody has died.
* Good, because it opens the "network" and "Internet" categories for
  criterion 4 without sacrificing criterion 1.
* Good, because the user can self-host the relay or not use it at all: there is
  nothing to seize, buy or coerce that breaks the tool.
* Bad, because there are two paths to test (with and without a network), and
  the offline mode must remain the one genuinely tested.
* Bad, because designing the relay protocol consumes hour budget. It is
  optional on purpose: if time gets tight, the relay is cut and the core is
  still a complete product.
* **Irreversible:** what is published cannot be withdrawn (ADR 0001). This
  ADR's boundary must be settled **before** the repository goes public (T-005).

### Confirmation

`crates/core` has no network dependencies: checkable with
`make check-no-network`. Any network capability lives in a separate crate, so
the separation is structural rather than a promise.

The core's tests must pass with no network access.

## More Information

The mitigation for "the maintainer does not survive for decades" is an MIT open
source core, an offline emergency kit, and full portability. In a managed
service that architecture would be a contingency plan; here it is the product.

Protocol and limits of the self-hosted companion:
[ADR 0008](0008-self-hosted-companion.md).
