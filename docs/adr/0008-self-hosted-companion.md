---
status: accepted
date: 2026-09-11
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

> **Resolution (2026-09-11).** This ADR stayed `proposed` because the protocol
> was not designed. It is designed below — blob format, mailbox encoding,
> expiry, escalation ladder, and the metadata enumeration — and the ADR moves
> to `accepted`. What the design changed relative to the proposal is recorded
> in *What the design changed*.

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

Chosen option: an **optional companion, self-hosted by the user**, shipped as a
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

## The protocol

### What the companion is

A content-addressed drop box. Clients `PUT` an opaque blob into a mailbox and
`GET` the blobs waiting in a mailbox. There is no other verb that matters: no
search, no listing of mailboxes, no account, no delivery receipt the sender can
read. The server holds bytes for a bounded time and forgets them.

Every state that matters to a recovery — quorum, delay, veto — is evaluated by
the **clients**, from signed material inside the blobs. The companion is never
consulted about whether a recovery may proceed, and its answers are never an
input to that decision. This is the structural reason a compromised or hostile
companion cannot cause a recovery: it can withhold and it can observe, and
those are the only two powers the design grants it.

### Blob format

A blob is a **sealed envelope with a clear-text header the server never reads
as meaning**:

```
blob := header || ciphertext
header := { v, mailbox, expires_at, size }
```

* **Sealing** uses X25519 + XChaCha20-Poly1305 anonymous sealed boxes from an
  audited library (`crypto_box`), per ADR 0004. The sender is ephemeral: each
  blob carries a fresh ephemeral public key, so two blobs to the same recipient
  are unlinkable to each other by sender. No primitive is implemented here.
* **The plaintext is a payload envelope**, not a bare share:
  `{ kind, package, issued_at, body, signature }`. `kind` is one of
  `share`, `renewal`, `recovery_notice`, `verification_reminder`. The
  `signature` is by the issuer's long-term key, so the recipient authenticates
  the message without the server having any part in it.
* **A share payload is exactly the `Share` struct already defined**
  (`crates/core/src/threshold.rs`): package, custodian, threshold, total,
  created, data, `split_id`, `commitment`. The companion changes nothing about
  it. A share that arrived through the companion and a share that arrived on a
  USB stick are the same bytes, and `verify` cannot tell them apart. That is
  deliberate: it is what makes the manual path an equivalence rather than a
  fallback.
* **Padding is mandatory.** Ciphertext is padded to the next multiple of 4 KiB.
  Without it, blob length distinguishes a share from a renewal from a notice,
  and the operator reads message type off the wire for free. Padding does not
  hide the *count* of blobs, only their kind.
* **The server validates only the header**: version, mailbox well-formedness,
  size ceiling (256 KiB after padding), and expiry in range. It never parses
  the ciphertext, and it has no key that would let it.

### Mailbox encoding

ADR 0008 already rules out accounts and registries, so a mailbox must be
derivable by exactly the two parties who need it and by nobody else.

A mailbox is **32 bytes, hex-encoded, derived per package and per epoch**:

```
mailbox = HKDF-SHA256(
    ikm  = X25519(sender_static_sk, recipient_static_pk),
    salt = split_id,
    info = "eternia/mailbox/v1" || package || epoch
)[0..32]
```

* The input keying material is the **shared secret** between the two parties,
  so both compute the same mailbox and no third party can. The recipient's raw
  public key never appears on the wire, which matters: a bare public key as an
  address would let anyone who ever saw a custodian's key recognise their
  traffic on any instance forever.
* `epoch` is the integer number of whole 30-day periods since the split's
  `created` date. **Mailboxes rotate monthly.** Long-term linkage of a mailbox
  to a relationship therefore decays: the operator sees a new address each
  month and must re-correlate by timing rather than by address.
* Clients poll the current epoch and the previous one, which absorbs clock
  skew without widening the window.
* Deriving from `split_id` scopes the address to one split. A regenerated split
  produces entirely new mailboxes, so shares from a superseded split cannot
  arrive in the live channel.

The honest limit: **rotation slows correlation, it does not defeat it.** An
operator who records all traffic sees the same set of mailboxes appear and
disappear on the same monthly boundary, and a package with five custodians
looks like five addresses rotating in lockstep. This is enumerated in *Observed
metadata* rather than claimed away.

### Expiry

* **Every blob carries `expires_at`, and the server enforces it.** Default TTL
  is **30 days**; the ceiling is **90 days**. A blob past expiry is deleted and
  returns the same "nothing here" as a mailbox that never existed.
* **A fetched blob is deleted on read**, after the client acknowledges with the
  blob's content hash. Acknowledgement is the only write a reader makes.
* **No archive, no backup, no audit log of deleted blobs.** The companion is a
  transport, and a transport that remembers is a database with a nicer name.
  Whoever hosts it should not be able to reconstruct last year's traffic from
  their own disk.
* **Expiry is not a safeguard.** A blob that expires unfetched means a delivery
  failed, and the client tells the user so. The consequence is that the user
  sends it another way, never that a recovery advances.

### The escalation ladder

ADR 0005 warns that multichannel DMS reintroduces the false positive mechanism
A eliminated. The ladder is therefore designed so that **notification failure
and notification spoofing are both inert**.

The ladder runs on the **holder's side** when a recovery request appears, to
make sure the veto window is actually noticed:

| Level | Channel | Opens at | What it says |
|---|---|---|---|
| 0 | In-app notice on any device holding the holder's key | T+0 | A recovery for package X was requested; veto here |
| 1 | Email to the holder's own addresses | T+0 | Same, plus how to open the app |
| 2 | SMS to the holder's own numbers | T+24 h | Same, shortened |
| 3 | Automated voice call to the holder's own numbers | T+72 h | Same, spoken |
| 4 | Email to the emergency contacts the holder named | T+7 days | "We could not reach the holder; please reach them by any means you have" |

What stops it: **a veto, or the delay elapsing.** Nothing else. A level that
fails to send is logged locally and the ladder continues to the next level. The
ladder never shortens the delay and never counts toward quorum.

Three properties make this safe to have at all, and they are the reason it is
acceptable to reintroduce a channel ADR 0005 warned about:

1. **Notification is an output, never an input.** No message sent by the ladder,
   and no acknowledgement of one, is consumed by any recovery decision. There is
   no "the holder did not answer, therefore proceed" rule anywhere in the
   design. A lost, blocked, spoofed or forged notification changes nothing about
   whether recovery is permitted — which still requires k custodians, the full
   delay, and no veto.
2. **Level 4 is a human relay, not a vote.** Emergency contacts are told to go
   find the holder. They cannot authorise, initiate or accelerate anything, and
   the message they receive contains no share material and no way to act on the
   recovery. Their address book position is not a cryptographic position.
3. **Veto is cheap and always available.** A veto is one signature by the
   holder's key from any device that holds it, and it needs no companion: a
   vetoed package is one the custodians' clients refuse to reconstruct, and the
   veto reaches them by the same channels shares do, including by hand.

**What it costs, stated plainly.** The ladder buys the holder's attention at
the price of a **notification-shaped correlation channel**: the operator of the
instance — and the SMS and voice providers, who are third parties the user
chose — learn that a recovery for some package began, and when, and which phone
numbers and addresses the holder considers their own. The providers learn that
from the message envelope even though the body is generic. This is a real cost,
it is not eliminated by self-hosting, and it is the specific reason level 2 and
above are **off by default** and each one must be switched on individually by
the user. The ladder's first two levels involve no third party at all, and they
are the ones that do most of the work.

A second cost: **an attacker who can predict the ladder can time a recovery
attempt for when the holder is unreachable.** The ladder does not defend
against this and cannot. The delay does: it is chosen by the holder to outlast
the longest period they expect to be unreachable, and a holder who travels for
a month should set a delay longer than a month.

### Manual equivalence

Every companion function, and how a user with no companion reaches the same
outcome. The manual column is not a degraded substitute: it produces the same
artefacts and leads to the same end state.

| Companion function | Manual equivalent | Same outcome because |
|---|---|---|
| Distribute shares to custodians | The app writes one share file and one printable QR page per custodian; the user hands, posts or messages them | The custodian ends holding the identical `Share` bytes. `verify` and `combine` cannot distinguish the two routes |
| Notify the holder that a recovery started | The initiating custodian's app produces a signed recovery notice as a file and a short code, and tells them to phone the holder; other custodians receive the same notice with their next contact | The holder learns a recovery began and can veto within the window. The veto itself never needed the companion |
| Carry mechanism B renewals to custodians | The app produces a signed renewal file per custodian, with an expiry date on its face, and prompts the holder on the schedule they chose | Each custodian's client holds a renewal with the same signature and validity, so the same clock runs on the same evidence |
| Multichannel DMS escalation | The holder nominates the same people as emergency contacts and tells them, once, what to do if the app ever contacts them or if they cannot reach the holder; the app prints that instruction sheet | Level 4 is a human relay in both cases. The automated levels compress days into minutes, which is speed, not capability |
| Remind custodians to verify their share | The app prints a verification date on the printable share kit, and the custodian runs `verify` on their own copy offline | `verify` needs only the custodian's own share (ADR 0012). The reminder changes when it happens, never whether it can |
| Deliver a veto to the custodians | The holder's signed veto is a file and a short code, delivered by any channel including read aloud; custodians' clients refuse to reconstruct a vetoed package | The veto is verified by signature, not by delivery path. A veto that arrives by phone binds exactly as one that arrives by relay |

The check that this rule is real, not aspirational: **no message the companion
carries is accepted by a client on the grounds that the companion carried it.**
Every payload is authenticated by signature and verified offline. If a payload
could only be validated by the server's word, the manual path would be
impossible, and that payload would not be in this protocol.

### Observed metadata

What the companion's operator can see, and what each item allows them to infer.
The instance belongs to the user, which changes who the observer is. It does not
change what is observable — and the operator is not always the holder: it may be
whoever seized, subpoenaed or compromised the host.

| Observed item | What it permits |
|---|---|
| Mailbox identifiers receiving traffic | Counts the distinct correspondents of the instance's user. A package with n custodians shows n addresses; the custodian count, and therefore an upper bound on the threshold, is readable from traffic alone |
| Timestamp of every PUT and GET | Reconstructs activity rhythm: when a split happened, when renewals are issued, when custodians last checked in. A renewal cadence exposes the DMS period, which is the holder's expected unreachability window |
| Correlation of PUT with later GET on the same mailbox | Pairs a sender with a recipient without knowing either identity, and confirms a message was actually collected. Repeated pairing over weeks builds a stable relationship graph even under monthly rotation |
| The monthly rotation boundary itself | Groups mailboxes that rotate together as belonging to one package. Rotation makes an address short-lived; it does not hide that five new addresses appeared the same day the five old ones stopped |
| Blob size after padding | Distinguishes a payload larger than 4 KiB from a small one. Padding removes the kind distinction among small messages; a large secret's share is still visibly large |
| Blob count per mailbox per period | Separates a quiet custodian from an active one, and reveals a burst. A burst of writes to every mailbox of one package at once is the visible signature of a recovery in progress |
| Source IP and TLS fingerprint of each connection | Locates and re-identifies clients across sessions and across mailbox rotations, defeating the rotation entirely for a client that does not use Tor or a VPN. This is the strongest item in the table |
| Poll timing of each client | Infers time zone and daily routine from when a client comes online, and detects when a custodian has stopped using the tool |
| Recovery-notice traffic specifically | Reveals that a recovery began and roughly when, because level 0 and level 1 traffic fans out to every custodian mailbox at once. Content stays sealed; the event does not |
| Provider-side envelopes for levels 2-4 | The SMS and voice providers — third parties, chosen by the user but not operated by them — learn the holder's numbers, the emergency contacts' numbers, and the timing of an escalation. This is outside the instance entirely and no self-hosting removes it |
| Configuration present on the host | Whoever holds the host reads the provider credentials, the notification addresses and the emergency-contact list from the instance's own configuration, without touching a single blob |

None of this reveals share material, the secret, the threshold value itself, or
who holds which share by name. All of it is a correlation channel, and the
honest summary is: **the companion cannot read the messages and can map the
relationships.** Anyone whose threat model includes traffic analysis of the host
should use manual mode, which is why manual mode is the default and the one the
documentation leads with.

### Limits of the companion

* **It only moves encrypted blobs.** It does not decrypt, does not validate
  content, and does not know the threshold or who holds which share.
* **No accounts.** Mailboxes addressed by derived key material: there is no
  registry to correlate.
* **No long persistence.** Blobs expire; it is not a store.
* **Third-party credentials belong to the user.** The Twilio or SMTP keys are
  theirs, they live in their instance, and they never pass through the core or
  the author.
* **No default instance.** The application does not ship pointing at any
  server: the user enters their own or uses manual mode.
* **Explicit degradation.** If the companion does not respond, the application
  says so and offers the manual route. It never sits there waiting.

### What the design changed

* The proposal said "mailboxes addressed by public key". That is wrong as
  stated: a bare public key is a permanent global identifier, worse for
  correlation than the accounts it was avoiding. Mailboxes are now derived from
  the pairwise shared secret and rotate monthly.
* The proposal admitted metadata exposure in one sentence. It is now an
  eleven-row enumeration, including the two items that are not about blobs at
  all — source IP and the credentials sitting on the host.
* Multichannel escalation is accepted, but levels 2 and above are **off by
  default**, because each one hands a third party the timing of a recovery.

### Consequences

* Good, because it removes the trusted operator without giving up
  notifications: the operator is the holder themselves.
* Good, because it brings back multichannel escalation, which is the most
  carefully considered part of the notification design.
* Good, because the recurring cost falls on whoever opts in, so the project can
  survive with no revenue.
* Good, because it covers "network" and "Internet" for criterion 4 without
  giving up criterion 1.
* Good, because notification is structurally an output: no ladder message is an
  input to any recovery decision, so a lost or spoofed notice cannot by itself
  advance anything.
* Bad, because **the companion sees metadata**: which mailboxes receive traffic
  and when. That is a real correlation channel, enumerated in *Observed
  metadata*. It has to be documented, not papered over by pretending "zero
  knowledge" means it observes nothing. The instance belonging to the user
  themselves mitigates it — it does not eliminate it, and it does not help at
  all once the host is seized or compromised.
* Bad, because the multichannel DMS **reintroduces the false positive** that
  mechanism A eliminated (ADR 0005). The three safeguards still apply: quorum,
  delay and veto. A missed notification reveals nothing on its own.
* Bad, because levels 2-4 leak recovery timing to SMS and voice providers who
  are third parties. Contained by making them opt-in per level, not by claiming
  the leak away.
* Bad, because these are two paths to maintain and test. Accepted with one
  clear rule: manual is tested first, and always.
* Bad, because self-hosting will never be trivial for somebody who does not
  know what a port is. That is precisely why no essential function rests on it.
* Bad, because the protocol adds an asymmetric primitive the core does not have
  today. It lives in the companion crate, from an audited library (ADR 0004),
  and `make check-no-network` keeps it out of the core.

### Confirmation

* `make check-no-network` still passes: the core gains no network dependencies.
* The companion lives in its own crate; the core does not reference it.
* A test that the application works **completely** with the companion down,
  offering the manual path.
* A test that the companion cannot reconstruct anything from what passes
  through it.
* A test that a share delivered through the companion and the same share
  delivered as a file are byte-identical and both satisfy `verify`.
* A test that a recovery does not advance when every ladder level fails to
  send, and does not advance when a forged notice is injected.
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

Still open, and deliberately not settled here: the signed-renewal format and
what happens when two custodians disagree about whether a renewal is still
valid. Those are ADR 0005's open items, not this ADR's, and they are carried by
T-017.

Packaging reference: one-command self-hosted tools — a Docker image,
configuration through environment variables, no external database.

Related: ADR 0004 (audited primitives only), ADR 0005 (quorum, delay, veto),
ADR 0007 (offline core, no trusted operator), ADR 0012 (what a share and its
commitment are).
