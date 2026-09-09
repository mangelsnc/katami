---
status: proposed
date: 2026-09-09
deciders: [mangel]
---

# Optional self-hosted companion

## Context and Problem Statement

The core works without a network (ADR 0007), but that leaves four practical
problems unsolved:

1. **Share distribution.** Splitting among five custodians means getting five
   files to five people. With no help, the user falls back on WhatsApp or
   email, which is exactly where those files should not be.
2. **Notifying the holder.** The veto window only protects if the holder finds
   out that somebody has started a recovery. With no notice there is no
   defence: it is a safeguard on paper.
3. **Mechanism B renewals** (ADR 0005). They have to reach the custodians
   periodically, for years.
4. **Long-term custody.** Nobody remembers to check in 2031 that a share
   generated in 2026 is still valid.

> **Second correction (2026-09-09).** The previous version of this ADR treated
> the component as a plain blob transport, and ruled out SMS, IVR and push on
> grounds of "recurring cost and infrastructure". That reasoning assumed the
> server would be operated by the author. **It is not:** the user hosts it
> themselves, with their own credentials.
>
> That dissolves both objections at once. Whoever hosts it is the person who
> already holds the secrets, so no trusted operator is added. And the cost
> falls on whoever chooses to take it on. Multichannel escalation — ruled out
> twice on mistaken premises — is available again.

## Decision Drivers

* The core must work **completely** without the companion (ADR 0007)
* No component may be able to read the user's secrets
* Criterion 2 (usability for non-technical people) weighs **more** than
  technical quality: self-hosting is a barrier most people will not cross
* ~200 h total budget, and this is the first thing to be cut
* Rule 4: strictly legal, no touching third-party systems

## Considered Options

* **Optional self-hosted companion, with an equivalent manual path**
* Minimal relay that only moves blobs
* Existing public relays (Nostr)
* Do not solve it

## Decision Outcome

Proposal: an **optional companion, self-hosted by the user**, shipped as a
Docker image with a single startup command, in a crate separate from the core.

### What it does

* **Distributes** shares and renewals to the custodians.
* **Notifies the holder** when somebody starts a recovery, which is what makes
  the veto window mean anything.
* **Multichannel DMS escalation** (email, SMS, phone call), using the provider
  credentials supplied by whoever hosts it.
* **Reminds about periodic share verification**, without reconstructing
  anything.

### The rule that governs it: the manual path is first class

**Everything the companion does can be done by hand, and the application walks
you through doing it.** It produces the files, the QR codes and the messages
that need sending; the user delivers them however they like.

The companion **automates what was already possible. It unlocks nothing new.**

This is not a concession: it is what protects criterion 2. A tool whose
essential function lives behind "spin up a Docker container and sign up for
Twilio" is excluding exactly the audience the contest values most. The only
real privilege of self-hosted mode is **unattended automation** — notices that
arrive without anybody sending them by hand — and that is convenience, not
capability.

Practical corollary: **manual mode is the one that gets genuinely tested and
the one demonstrated to the jury.** If manual works, automated is a bonus; the
other way round does not hold.

### Limits of the companion

* **It only moves encrypted blobs.** It does not decrypt, does not validate
  content, and does not know the threshold or who holds which share.
* **No accounts.** Mailboxes addressed by public key: there is no registry to
  correlate.
* **No long persistence.** Blobs expire; it is not a store.
* **Third-party credentials belong to the user.** The Twilio or SMTP keys are
  theirs, they live in their instance, and they never pass through the core or
  the author.
* **No default instance.** The application does not ship pointing at any
  server: the user enters their own or uses manual mode.
* **Explicit degradation.** If the companion does not respond, the application
  says so and offers the manual route. It never sits there waiting.

### Consequences

* Good, because it removes the trusted operator without giving up
  notifications: the operator is the holder themselves.
* Good, because it brings back multichannel escalation, which is the most
  carefully considered part of the notification design.
* Good, because the recurring cost falls on whoever opts in, so the project can
  survive with no revenue.
* Good, because it covers "network" and "Internet" for criterion 4 without
  giving up criterion 1.
* Bad, because **the companion sees metadata**: which mailboxes receive traffic
  and when. That is a real correlation channel. It has to be documented, not
  papered over by pretending "zero knowledge" means it observes nothing. The
  instance belonging to the user themselves mitigates it — it does not
  eliminate it.
* Bad, because the multichannel DMS **reintroduces the false positive** that
  mechanism A eliminated (ADR 0005). The three safeguards still apply: quorum,
  delay and veto. A missed notification reveals nothing on its own.
* Bad, because these are two paths to maintain and test. Accepted with one
  clear rule: manual is tested first, and always.
* Bad, because self-hosting will never be trivial for somebody who does not
  know what a port is. That is precisely why no essential function rests on it.

### Confirmation

* `make check-no-network` still passes: the core gains no network dependencies.
* The companion lives in its own crate; the core does not reference it.
* A test that the application works **completely** with the companion down,
  offering the manual path.
* A test that the companion cannot reconstruct anything from what passes
  through it.
* Third-party credentials never appear in the core or in its tests.

## Pros and Cons of the Options

### Minimal relay that only moves blobs

* Good, because it is the smallest possible surface.
* Bad, because it wastes the opportunity: if the user is already hosting
  something, having it notify as well costs little more and solves the veto
  window problem.

### Existing public relays (Nostr)

* Good, because there is nothing to host and the network already exists.
* Bad, because the metadata ends up with third parties nobody chose.
* Bad, because it adds an external dependency whose availability we do not
  control, in a tool that has to last years.

### Do not solve it

* Good, because it is free and keeps the scope minimal.
* Bad, because the user will end up sending shares over WhatsApp. A design that
  ignores what people will actually do is not finished.

## More Information

Still to design (T-006): blob format, mailbox addressing, expiry policy, the
DMS escalation protocol, and what happens when two custodians disagree about
whether a renewal is still valid (ADR 0005).

Packaging reference: one-command self-hosted tools — a Docker image,
configuration through environment variables, no external database.

**Status `proposed` on purpose:** the protocol is not designed. Nothing of the
companion gets implemented until this ADR moves to `accepted`.
