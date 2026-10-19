---
status: superseded by 0018
date: 2026-09-11
deciders: [mangel]
---

# Optional self-hosted companion

> **Supersession pending (2026-10-18).** The owner decided on 2026-10-18 that
> the application itself is self-hosted and sends its own notices, so there is
> no separate companion. ADR 0018 lists what of this design survives. T-006,
> which resolved this ADR, is still in review with two manual criteria open; ADR
> 0018 proposes how to close it before this status changes. [ADR
> 0018](0018-self-hosted-web-application.md) (proposed) supersedes this
> decision. This status changes to `superseded by 0018` when ADR 0018 is
> accepted; until then the text below is kept as written and no longer describes
> the direction of the project.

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

* **Sealing** uses X25519 + XChaCha20-Poly1305 sealed boxes from an audited
  library (`crypto_box`), per ADR 0004. Each blob carries a **fresh ephemeral
  public key** for the sealing, so two blobs are unlinkable to each other by
  their transport keys. The sender's *static* key is used only to derive the
  mailbox address and to sign the payload inside — it never appears on the
  wire. No primitive is implemented here.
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

### Derivation encoding

Several `info` and `salt` arguments in this document carry more than one field,
and **every multi-field argument is length-prefixed, never bare
concatenation**. Written out:

```
F(x)        := u64_be(len(x)) || x            -- one framed field
enc(a,b,..) := F(a) || F(b) || ...            -- a framed field sequence
```

where `u64_be(n)` is `n` as eight big-endian bytes, lengths count bytes, and
every field is encoded as UTF-8 bytes unless it is already a byte string.
`epoch` is a number, so it enters as `u64_be(epoch)` — fixed width, and framed
like every other field. The `||` inside this definition is unframed, and it is
unambiguous because each operand is preceded by its own length. It is the only
unframed concatenation in any *derivation input* in this document; the one
other `||` here, `blob := header || ciphertext`, is a wire format the server
parses from an explicit header rather than an input to a hash, so ambiguity is
not reachable.

**This encoding is injective: distinct field sequences always produce distinct
byte strings.** Parsing left to right, the first eight bytes give the length of
the first field exactly, hence its extent, hence the start of the second, and so
on to the end — the decoding is unique, so no two different sequences can share
an encoding. Distinct inputs therefore reach HKDF as distinct bytes, and two
derivations agreeing on an output is reduced to a collision in the hash rather
than left as an encoding accident.

That property is not decorative. `package` is a user-chosen string of arbitrary
length sitting next to `epoch` in two of the derivations below. Under bare
concatenation, `package = "a"` with `epoch = 12` and `package = "a1"` with
`epoch = 2` would produce identical bytes and therefore **one mailbox address
for two different packages** — a blob written for one landing at an address the
other's custodian polls. Framing is what makes that impossible rather than
unlikely: a domain label alone does not separate fields *within* a derivation,
it only separates one derivation from another.

This is the same discipline the core already applies where it hashes structured
data: `crates/core/src/integrity.rs` length-prefixes every absorbed field with a
`u64` big-endian length for exactly this reason, and
`framing_prevents_digest_collisions` in `crates/core/tests/integrity.rs` fixes
the property so it cannot be dropped. Using the same rule here is deliberate,
and it is encoding discipline rather than a new construction — the primitives
stay the audited ones (ADR 0004).

Throughout the rest of this document, `enc(...)` is written explicitly in every
derivation so no reader has to assume it.

### Identity keys and enrolment

The protocol needs an asymmetric identity the core does not have: the core's
only key material is symmetric and password-derived (`crates/core/src/keys.rs`),
and a share carries no public key. **The companion crate therefore owns a
long-term X25519 key pair per participant**, generated on first run of the
companion-enabled client, from an audited library (ADR 0004). It is a companion
identity, not a core one: a user who never enables the companion never
generates it, and no share format changes.

That key has to reach the other party somehow, and **no derivation can create
first contact out of nothing.** Before a split exists there is no `split_id`,
no commitment, and no shared secret — the only thing that exists is the fact
that the holder knows who their custodians are and has some way to reach each
one, because otherwise they could not hand over a share at all.

So enrolment is **an explicit out-of-band step, stated rather than assumed**:

1. The holder's app generates, per custodian, a random 32-byte **rendezvous
   secret** and displays it as a short code and a QR (the same kit format the
   manual path already prints).
2. The holder gives that code to the custodian **over whatever channel they
   would have used to hand over the share by hand** — in person, by post, read
   aloud on a phone call they recognise the voice on. This channel's
   authenticity is what authenticates everything after it, and the app says so
   in those words.
3. Both sides derive the **enrolment mailbox** from the rendezvous secret
   alone:

```
enrolment_mailbox = HKDF-SHA256(
    ikm  = rendezvous_secret,
    salt = "",
    info = enc("eternia/mailbox/enrol/v1", package)
)[0..32]
```

4. Each side writes one blob to that mailbox containing its **X25519 static
   public key**. No public key is available to seal to yet, so this one blob is
   protected symmetrically instead: XChaCha20-Poly1305 under a second key
   derived from the same rendezvous secret with a different, framed `info`
   (`enc("eternia/enrol-key/v1", package)`, which shares no encoding with the
   mailbox `info` above because the domain labels differ in the first framed
   field), which both encrypts the key and authenticates it
   — an eavesdropper on the server sees ciphertext, and anyone who did not
   receive the code out of band cannot substitute a key of their own. Both
   sides then display the resulting key fingerprint so it can be compared
   aloud, which is what catches an attacker who did intercept the code.
5. The enrolment mailbox is **single-use**: after the exchange both sides stop
   polling it, and its blobs carry the shortest TTL in the protocol (7 days). A
   rendezvous secret that leaks after that window buys nothing, because the
   address it addresses is no longer read.

What this costs, plainly: **the companion does not remove the out-of-band step,
it shrinks it.** The manual path hands over a share file per custodian, every
time the split is regenerated. The companion path hands over one short code per
custodian, once. That is a real saving in effort and in the number of times a
secret-bearing file travels over a consumer messaging app — but a user who has
no trustworthy channel at all to reach their custodians gains nothing from the
companion, and should use the manual path, which at least does not pretend
otherwise.

### Mailbox encoding

ADR 0008 already rules out accounts and registries, so a steady-state mailbox
must be derivable by exactly the two parties who need it and by nobody else.

Once enrolment has happened and the custodian holds their first share, a
mailbox is **32 bytes, hex-encoded, derived per package and per epoch**:

```
mailbox = HKDF-SHA256(
    ikm  = X25519(sender_static_sk, recipient_static_pk),
    salt = split_id,
    info = enc("eternia/mailbox/v1", package, u64_be(epoch))
)[0..32]
```

* The input keying material is the **shared secret** between the two parties,
  so both compute the same mailbox and no third party can. The recipient's raw
  public key never appears on the wire, which matters: a bare public key as an
  address would let anyone who ever saw a custodian's key recognise their
  traffic on any instance forever.
* **`split_id` is available here and only here.** It is computed from the share
  materials (`crates/core/src/integrity.rs`), so it does not exist until the
  split does — which is precisely why the first share cannot arrive at this
  address and arrives at the enrolment mailbox instead. From the moment a
  custodian holds a share they hold its `split_id`, and every later message of
  that split is addressed this way.
* Deriving from `split_id` scopes the address to one split, and that scoping is
  **absolute**: no material of one split is ever written to another split's
  address space, in either direction. A regenerated split produces entirely new
  mailboxes, so shares from a superseded split cannot arrive in the live
  channel — and, just as importantly, a *new* split's material never arrives in
  a superseded one's.
* That absolute scoping is what forces a third address. A regenerated split
  faces the same first-contact problem as the original one — its `split_id`
  does not exist until it is computed, so its steady-state mailbox cannot carry
  its own first share — but re-running enrolment is not necessary either,
  because the two parties already hold each other's static keys. The first
  share of every split after the first is therefore delivered to a **handoff
  mailbox**, derived from material that exists before any split and never goes
  stale:

```
handoff_mailbox = HKDF-SHA256(
    ikm  = X25519(sender_static_sk, recipient_static_pk),
    salt = enc("eternia/handoff/v1"),
    info = enc("eternia/mailbox/handoff/v1", package, u64_be(epoch_handoff))
)[0..32]
```

  It is the same shared secret and the same per-epoch rotation as a
  steady-state mailbox; only the salt differs, which is what keeps it outside
  every split's address space rather than inside the previous one's. A custodian
  polls their handoff mailbox for as long as they hold any share of that
  package, which is exactly the period during which a regeneration can reach
  them, so delivery does not depend on them still polling a chain they have no
  reason to keep reading. Once the new split's first share is collected, the
  custodian derives the new steady-state mailbox from the `split_id` it carries
  and everything after it travels there.
* **The handoff mailbox is the price of the scoping guarantee, and it is stated
  rather than hidden.** It is one address per custodian per package that
  persists across regenerations, so it is the one address in the protocol whose
  rotation is not also scoped by a split. It rotates monthly like every other
  mailbox, but an operator correlating across a regeneration boundary has one
  continuous relationship to follow where the steady-state addresses would have
  gone dark. This is enumerated in *Observed metadata*.
* **Two packages cannot collide on one address**, and that is a consequence of
  the framing rather than of `package` being well-behaved. For a fixed pair of
  parties the handoff derivation's `ikm` and `salt` are both constant, so
  `package` inside `info` is the only thing separating one package from another.
  `package` is a user-chosen string (`crates/core/src/threshold.rs`), so under
  bare concatenation two of them could produce the same `info` — see *Derivation
  encoding*. With the framing, distinct `(label, package, epoch)` triples encode
  to distinct byte strings, so distinct triples derive distinct mailboxes.
* **`epoch` follows the clock of the split whose address is being derived**,
  which removes the ambiguity at the one moment two splits are in play. A
  steady-state mailbox uses the `created` date of *its own* split — the split
  whose `split_id` is in the salt — so the old split's chain uses
  `created_old`, the new split's chain uses `created_new`, and neither party
  ever needs a `created` they do not yet hold. A handoff mailbox is not scoped
  to a split at all, so `epoch_handoff` counts from the **enrolment date**: the
  date both parties completed the key exchange, which each recorded then and
  which no later regeneration changes. In every case `epoch` is the integer
  number of whole 30-day periods since that reference date. **Mailboxes rotate
  monthly.** Long-term linkage of a mailbox to a relationship therefore decays:
  the operator sees a new address each month and must re-correlate by timing
  rather than by address.
* Clients poll the current epoch and the previous one. **This is sound only
  because the TTL ceiling is bounded by one epoch** — see *Expiry*. A blob is
  written no earlier than the start of its epoch and dies at most 30 days
  later, so it cannot outlive the two-epoch window a reader polls. The trade
  this buys is one epoch of clock skew, roughly 30 days, which is far more than
  any plausible client clock error; the trade it costs is that a blob can never
  wait longer than 60 days for a reader who never comes.

The honest limit: **rotation slows correlation, it does not defeat it.** An
operator who records all traffic sees the same set of mailboxes appear and
disappear on the same monthly boundary, and a package with five custodians
looks like five addresses rotating in lockstep. This is enumerated in *Observed
metadata* rather than claimed away.

### Expiry

* **Every blob carries `expires_at`, and the server enforces it.** Default TTL
  is **30 days**, and so is the **ceiling**: no blob may be given a TTL longer
  than one epoch, and the server rejects a header that asks for one. Enrolment
  blobs carry 7 days. A blob past expiry is deleted and returns the same
  "nothing here" as a mailbox that never existed.
* **The ceiling equals the epoch on purpose, and that is a constraint, not a
  coincidence.** Clients poll two epochs; a blob whose TTL exceeded one epoch
  could still be alive at an address nobody polls any more. An earlier version
  of this design allowed a 90-day ceiling alongside a 30-day epoch, which left
  a blob written late in an epoch unreachable for up to 60 days while it sat
  undeleted on the server. Either the epoch bounds the TTL or the polling
  window has to span the TTL ceiling; this design bounds the TTL, because
  polling more epochs means presenting more addresses per poll and handing the
  operator a wider view of one relationship at a time.
* **What the bound costs:** a custodian who does not open the app for more than
  two months misses the delivery, and the sender is told it expired unfetched
  and must send it again. That is the deliberate trade — an undelivered share
  the holder is told about, rather than a share sitting on a server for a
  quarter.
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
| Enrol a custodian (exchange identity keys) | Nothing to do: the manual path has no identity keys, because it has no addresses to derive. The user hands over the share itself by the same channel the companion path uses for the rendezvous code | Both paths require one authentic out-of-band contact per custodian before anything can be delivered. The companion path spends it on a short code, the manual path spends it on the share |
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
| The handoff mailbox, which survives regeneration | One address per custodian per package persists across splits, so an operator watching a regeneration sees the old split's addresses go dark and the new split's appear, joined by a single address that wrote to both sides of the boundary. That link says "the same two parties, re-split" where the steady-state addresses alone would have looked like an ended relationship and an unrelated new one |
| The monthly rotation boundary itself | Groups mailboxes that rotate together as belonging to one package. Rotation makes an address short-lived; it does not hide that five new addresses appeared the same day the five old ones stopped |
| Blob size after padding | Distinguishes a payload larger than 4 KiB from a small one. Padding removes the kind distinction among small messages; a large secret's share is still visibly large |
| Blob count per mailbox per period | Separates a quiet custodian from an active one, and reveals a burst. A burst of writes to every mailbox of one package at once is the visible signature of a recovery in progress |
| Source IP and TLS fingerprint of each connection | Locates and re-identifies clients across sessions and across mailbox rotations, defeating the rotation entirely for a client that does not use Tor or a VPN. This is the strongest item in the table |
| Poll timing of each client | Infers time zone and daily routine from when a client comes online, and detects when a custodian has stopped using the tool |
| Recovery-notice traffic specifically | Reveals that a recovery began and roughly when, because level 0 and level 1 traffic fans out to every custodian mailbox at once. Content stays sealed; the event does not |
| Provider-side envelopes for levels 2-4 | The SMS and voice providers — third parties, chosen by the user but not operated by them — learn the holder's numbers, the emergency contacts' numbers, and the timing of an escalation. This is outside the instance entirely and no self-hosting removes it |
| **Absence** of traffic on a known mailbox | Silence is an observable, and it is not the absence of information. A mailbox that stops receiving says a custodian dropped out, died, or was told to stop; a package whose mailboxes all go quiet says the holder abandoned the tool or lost access. Nothing in this design pads or covers silence, so an operator reading a gap is reading a real event |
| **Absence** of a poll from a client that used to poll | Distinguishes a custodian who is unreachable from one who is refusing. Combined with recovery-notice traffic, it tells the operator which custodians did *not* come to collect a notice — which is exactly the set an attacker would want to know is not watching |
| Error responses the server returns | A rejected header — bad version, oversize blob, TTL past the ceiling, malformed mailbox — tells the operator which client is misconfigured or on an old version, and fingerprints the client build. A 404 on a GET distinguishes "never written" from "already collected" only if the operator is also watching writes, which it is |
| Retry patterns after a failed request | Client retry timing and backoff are a behavioural fingerprint that survives mailbox rotation, and a burst of retries marks the moment a client believed a delivery mattered |
| What the Docker image logs by default | The image ships with request logging **off by default**, because the default configuration of a transport is part of its threat model and an access log is a permanent record of exactly the correlations this table enumerates. Whoever hosts it can turn logging on, and if they do, every row above becomes durable on disk rather than transient in memory. The documentation states this where the operator will read it, not only here |
| Configuration present on the host | Whoever holds the host reads the provider credentials, the notification addresses and the emergency-contact list from the instance's own configuration, without touching a single blob |

None of this reveals share material, the secret, the threshold value itself, or
who holds which share by name. Everything else is a correlation channel, and
the honest summary is: **the companion cannot read the messages, and it can
build a durable map of who talks to whom, how often, and when they stop.**

That second half deserves more than the word "relationships". With source IP
and TLS fingerprint in the table, rotation is defeated outright for any client
not behind Tor or a VPN: the operator does not have to infer that five
addresses belong to one package, it can read the same client behind all of
them. Absence is legible too, so the map includes who left. What survives is
confidentiality of content, not unobservability of the relationship — and the
threat model should say those are different guarantees, because a holder who
hears "the server cannot read anything" will assume they got both.

Anyone whose threat model includes traffic analysis of the host should use
manual mode, which is why manual mode is the default and the one the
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
* Derived addressing **cannot bootstrap itself**, and an earlier version of
  this design did not say so. The steady-state derivation is salted with
  `split_id`, which is computed from the share materials and therefore does not
  exist until the split does — so the first share could not be delivered to the
  address it was supposed to arrive at. The fix is not a cleverer derivation:
  it is admitting that first contact needs an out-of-band step, specifying it
  (*Identity keys and enrolment*), and stating that the companion shrinks that
  step rather than removing it.
* The companion requires an asymmetric identity **the core does not have**.
  Rather than add one to the core, the key pair belongs to the companion crate
  and is generated only by users who enable the companion.
* Regeneration does not reuse the superseded split's mailbox. Delivering a new
  split's first share into the old split's address space would have contradicted
  the scoping guarantee that justifies salting with `split_id` in the first
  place, and would have depended on the custodian still polling a chain they
  have no reason to keep reading — which, with ADR 0005 renewals running for
  years, is the normal case rather than a corner. A separate handoff mailbox
  carries that first share instead, at the cost of one address per custodian
  per package that an operator can follow across a regeneration boundary.
* The TTL ceiling dropped from 90 days to 30. A ceiling longer than the epoch
  contradicted the two-epoch polling window and left blobs alive at addresses
  nobody polls.
* The proposal admitted metadata exposure in one sentence. It is now the
  row-per-item enumeration in *Observed metadata*, including the items that are
  not about blobs at all — source IP, the credentials sitting on the host — and
  the class the first enumeration missed entirely, which is absence: silence on
  a known mailbox and a client that stopped polling are both readable events.
  No row count is repeated here, on purpose: the table is the enumeration, and
  a number written beside it goes stale the moment a row is added.
* Multichannel escalation is accepted, but levels 2 and above are **off by
  default**, because each one hands a third party the timing of a recovery.

### Consequences

* Good, because it removes the trusted operator without giving up
  notifications: nobody the user did not choose is in the path, and no
  third-party instance accumulates many users' traffic. This is a statement
  about *who is not there*, and it is the only form of it this design can make
  honestly — see the corresponding Bad, which is the same fact seen from the
  day the host changes hands.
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
  knowledge" means it observes nothing. **Self-hosting is not a mitigation of
  this, and this ADR does not claim it as one.** It changes who the observer is
  by default; it does nothing to what is observable. The day the host is
  seized, subpoenaed or compromised, the adversary inherits a machine that was
  built to be trusted by its own user, with every correlation in the metadata
  table intact and no operator adversary ever designed against. Concentrating
  the data on a box the holder controls makes it easier to reach, not harder,
  for anyone who can reach the holder.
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
* A test that a custodian with no prior contact can receive their first share:
  enrolment from a rendezvous code alone, then delivery, with no address
  derived from material that does not yet exist.
* A test that the server rejects a header whose TTL exceeds one epoch, so the
  two-epoch polling window cannot be outlived.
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
