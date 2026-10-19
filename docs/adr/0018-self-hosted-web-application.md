---
status: accepted
date: 2026-10-18
deciders: [mangel]
consulted: []
informed: []
---

# A self-hosted web application, operated only by its owner

Supersedes [ADR 0007](0007-offline-core-no-trusted-operator.md) and
[ADR 0008](0008-self-hosted-companion.md) once accepted.

## Context and Problem Statement

ADR 0007 made Eternia an offline-capable desktop core with no trusted operator,
and ADR 0008 added an optional companion that could only move sealed blobs. The
owner has since decided the product differently. In his words (2026-10-18):

> "We are not going to have an app. All is going to be a web app. The ADR that
> talks about offline system is now deprecated."
>
> "The app is self hosted by each owner."
>
> "No real accounts. The owner needs to use the user and password configured to
> access the vault website."

This ADR records what that decision replaces, what it costs, and which earlier
properties still hold. The direction is the owner's and is not reopened here.
What this ADR adds is the accounting.

## Decision Drivers

* The owner's decision above, which is authoritative on product direction
* Contest criterion 1 (privacy impact) still carries the most weight, so what
  is lost has to be stated precisely and not blurred
* Contest rule 3: a non-technical person has to be able to install and use it
* ADR 0004 (no home-made cryptography) and ADR 0012 (share integrity by
  commitment) are not affected by where the code runs
* Whatever is published is irreversible (ADR 0001), so the trust model the
  repository claims must be the one the code has

## Considered Options

* **A. One web application per owner, run by that owner**: a server process on
  a machine the owner controls, serving a browser interface to the owner and an
  unlock page to the heirs
* **B. Keep the desktop core and add the web app beside it**
* **C. A shared, multi-tenant hosted service**

## Decision Outcome

Chosen option: **A**, because it is what the owner decided, and B and C both
contradict that decision (B keeps the desktop application he dropped, C adds
accounts and an operator who is not the owner).

### What the system is

* **One instance per owner.** The owner runs it, on a machine or a rented server
  of their choice. There is no instance run by the author, and the project ships
  no default address.
* **No accounts.** The instance has one login, a username and password the owner
  writes in its configuration file. Heirs have no login at all: they reach the
  unlock page through a link (ADR 0015, ADR 0016).
* **The instance holds the ciphertext; the heirs hold the shares.** Vault
  contents are stored encrypted on the instance. The key that opens them is
  split among the heirs, and no share is stored on the instance (ADR 0015).
* **It runs the dead man's switch itself.** Check-in requests and the heirs'
  notice are sent by the instance through providers the owner configures
  (ADR 0016). There is no separate companion.

### The trust model, restated

ADR 0007's principle was "no trusted operator: no component may be able to
read the user's secrets". **That principle no longer holds and this ADR does
not claim it.** The replacement is narrower:

**The only operator is the owner's own instance.** Nobody else is in the path:
not the author, not a shared service. But the instance is trusted, and it is
trusted with a lot:

* When heirs unlock a vault, they type their shares into a page the instance
  serves, the instance combines them, decrypts the documents and builds the zip.
  **For that moment the instance holds the shares, the vault key and the
  plaintext in memory.**
* Whoever controls the instance's code controls that page. A modified instance
  can record the shares and the plaintext of every unlock.
* The instance decides when the dead man's switch activates (ADR 0016). Whoever
  controls it can activate it early, or never.
* The instance stores in clear what it needs to work unattended: the heirs'
  names, emails and phone numbers, the vault names and thresholds, the provider
  credentials, and the switch's schedule.

What still holds against someone who takes **a copy of the instance's disk**
without the shares or the vault password: the documents. They are stored
encrypted under a per-vault key that is not on the disk in usable form
(ADR 0015). That is the remaining confidentiality claim, and it is about data
at rest, not about a running instance.

### What survives from the superseded ADRs

| Property | Status | Why |
|---|---|---|
| `crates/core` has no network dependency (`make check-no-network`) | **Kept** | The cryptography stays a library with no I/O, testable against official vectors in isolation. Network capability lives in a separate server crate, so the separation stays structural |
| Never write our own cryptography (ADR 0004) | **Kept** | Unaffected by where the code runs |
| Share integrity by commitment, never called VSS (ADR 0012) | **Kept** | The unlock page uses it to discard bad or stale inputs (ADR 0015) |
| Provider credentials belong to the user and never pass through the author (ADR 0008) | **Kept** | The owner configures their own providers on their own instance |
| No default instance (ADR 0008) | **Kept** | The project ships software, not a service |
| Request logging off by default (ADR 0008) | **Kept, and stricter** | Unlock requests carry shares. No request body is ever logged, whatever the log level |
| Works completely without a network (ADR 0007) | **Dropped** | The product is a web application |
| No trusted operator (ADR 0007) | **Dropped** | Replaced by "the only operator is the owner's own instance", above |
| The manual path is first class; the companion unlocks nothing new (ADR 0008) | **Dropped** | The instance is required. There is no manual path for the switch or for unlock |
| Blob drop box, mailbox derivation, enrolment, escalation ladder (ADR 0008) | **Dropped** | Nothing travels between parties through the instance except the notices of ADR 0016 |
| Out of scope: accounts, subscriptions, a share held by a third party, notarial escrow, death verification as a service (ADR 0007) | **Kept** | None of them becomes possible or necessary with one owner per instance |

### Consequences

* Good, because heirs need only a browser and a link. No software to install,
  no file to keep besides their share.
* Good, because the owner can add and change documents at any time, and there
  is one copy of the ciphertext to manage instead of snapshots handed out.
* Good, because deleting a vault now means something: the heirs hold only key
  shares, so once the instance's ciphertext is gone (and any backup of it), the
  shares open nothing.
* Good, because the dead man's switch can gate unlock for real: before
  activation the instance does not serve the unlock page (ADR 0016). That gate
  is enforced by the instance's code, not by cryptography.
* Bad, because **criterion 1 weakens**. "Nobody can read your secrets" becomes
  "your own server can, at the moment of unlock, and anyone who controls it".
  The project must stop saying the former, in the README and the
  documentation, before it is published.
* Bad, because **the instance has to be reachable from the internet**. The owner
  clicks check-in links from their mail client and heirs open the unlock link
  from theirs, wherever they are. That means a public address and HTTPS, which
  is a real self-hosting burden and the biggest obstacle to rule 3. ADR 0019
  addresses packaging; hosting guidance is open work.
* Bad, because **the instance is a single point of failure**. If it is down,
  lost, or its disk is gone when it is needed, the heirs' shares open nothing.
  ADR 0007's "nothing to seize that breaks the tool" no longer holds. Backups of
  the data directory are the owner's responsibility, and the documentation must
  say so plainly.
* Bad, because **seizing the host now yields metadata and leverage**: the
  heirs' contacts, the schedule of the switch, and a server whose next unlock
  can be recorded. Self-hosting changes who the operator is. It does not make
  the operator harmless.
* Bad, because work already done for the desktop model is set aside: the
  companion protocol (ADR 0008, T-006) and the renewal design it fed (T-017).
  The core library is not affected.

### Confirmation

* `make check-no-network` still passes, and covers every crate that is not the
  server.
* The server crate is the only one with an HTTP dependency, and the core does
  not depend on it.
* A test that an unlock request's body appears in no log output at the most
  verbose level.
* A test that no share is written to the instance's data directory at vault
  creation.

## Pros and Cons of the Options

### B. Desktop core plus web app

* Good, because the offline path and its stronger trust model would survive.
* Bad, because the owner decided against an app, and two products cannot be
  built in the remaining budget.

### C. Shared hosted service

* Good, because nobody would need to self-host.
* Bad, because it brings back accounts and an operator who is not the owner,
  which the owner ruled out and ADR 0007's out-of-scope list still excludes.

## More Information

**T-006 and ADR 0008.** ADR 0008's file reads `accepted`, but T-006, the task
that resolved it, is still in `review`, waiting on two manual criteria only the
owner can close (ADR 0014): whether the manual-equivalence table and the
metadata table are adequate. Both tables describe a design this ADR withdraws.
Proposed resolution, for the owner to take (indexed in
`docs/tasks/OPEN-QUESTIONS.md` as Q-015):

1. The owner closes T-006's two manual criteria as **not judged, superseded**,
   with that reason in `resolved_by`'s note. The verifier then passes T-006 on
   its automated criteria. This records honestly that ADR 0008 was accepted by
   the work and never confirmed by the owner, without pretending the tables were
   judged.
2. Only after T-006 is `done` does ADR 0008's status change to
   `superseded by 0018`. Doing it earlier would break T-006's first criterion
   (`status: accepted|rejected`) while the task is still under review.

The status of ADR 0007 and ADR 0008 changes to `superseded by 0018` when this
ADR is accepted. Until then each carries a notice pointing here.

Related: ADR 0001, ADR 0004, ADR 0005, ADR 0007, ADR 0008, ADR 0012,
ADR 0015, ADR 0016, ADR 0019.
