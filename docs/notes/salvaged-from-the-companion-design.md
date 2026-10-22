# Salvaged from the withdrawn companion design

T-006 designed a protocol for a *companion*: a small self-hosted relay that
carried encrypted blobs between a holder and their custodians. ADR 0018
withdrew it — the application itself is self-hosted and sends its own notices,
so there is no companion and no protocol to build.

The design took five rounds, and each round corrected a real defect. Most of
that correction is about the companion and dies with it. What follows is the
part that is **not** about the companion: findings that constrain the
check-in pipeline (ADR 0016) and the server (ADR 0019), written down so the
next design does not rediscover them by failing.

This note is a record, not a decision. Nothing here is binding until an ADR
adopts it.

## 1. A notification must be structurally an output, never an input

The escalation ladder was judged safe on one property: no ladder message, and
no acknowledgement of one, is an input to any recovery decision. A lost,
blocked, delayed or forged notice therefore cannot advance anything — it can
only fail to inform.

This is the property to preserve in the ADR 0016 pipeline. The moment a
check-in reply, a delivery receipt or a provider callback becomes something
the switch *reads* to decide whether to activate, an attacker who controls a
mail provider controls the switch. Keep the clock authoritative and the
messages advisory.

## 2. Framing: length-prefix every field before it reaches a hash or a KDF

`F(x) := u64_be(len(x)) || x` and `enc(a, b, ...) := F(a) || F(b) || ...`,
which is what `crates/core/src/integrity.rs` already applies to every
absorbed field.

The collision this closes is reachable, not theoretical: `package='a'` with
`epoch=12` and `package='a1'` with `epoch=2` concatenate to the same bytes.
Any derivation the server adds — session keys, unlock-link tokens, heir
addressing — needs the same rule.

A related correction this forced: ADR 0012 wrote its commitment as
`SHA-256(domain_label || split_id || participant_id || share_bytes)`,
unframed, while the code implements the framed form. The notation was
corrected. **When a document writes a derivation, it must write the framing,
because a reader implements the notation.**

## 3. A claim about a document must be scoped to that document

Four of the five defects were overclaims, and the last one is the pattern in
its clearest form: "it is the only unframed concatenation in any derivation
input" was false the moment another ADR wrote one. The claim was true of its
own document and false of the project.

Worth carrying into the README and the install guide, where the same shape of
claim is easy to make about the whole system.

## 4. Metadata enumeration: absence is observable

The metadata table grew from 11 rows to 17 across the rounds. The classes that
were missed on the first pass, and that a self-hosted server still exposes:

- **Silence on a known address** — not polling is itself a signal.
- **A client that stopped polling**, which combined with recovery traffic
  names exactly who did not come to collect a notice.
- **Error responses** as a client fingerprint.
- **Retry patterns** as a behavioural fingerprint.
- **Source IP and TLS fingerprint**, the strongest item: for a client not
  behind Tor or a VPN it defeats address rotation outright. The operator does
  not have to infer that several addresses belong to one package.

The owner's instance sees all of this about the heirs. ADR 0018 already says
the instance is trusted; this is the concrete list of what that trust covers,
and it belongs in the trust-model section of the README (T-035).

## 5. Self-hosting does not mitigate what seizure removes

An earlier draft listed "the operator is the holder themselves" as a
mitigation for metadata exposure. It was removed: seizure of the machine is
precisely the case that removes the mitigation, so it cannot be offered as
protection against it.

What survives honestly: nobody the user did not choose is in the path, and no
third-party instance accumulates many users' traffic. That is the claim the
README may make — not that the exposure is absent.

## 6. A specified property with nothing enforcing it is a promise

The framing rule was specified in prose and nothing tested it, because the
companion was never built. The core's equivalent property is held by
`framing_prevents_digest_collisions`. Any derivation the server introduces
needs its own test fixing the same property, or the document is describing an
intention.

## What died with the companion

For completeness, so nobody looks for it: the X25519 + XChaCha20-Poly1305
sealed-envelope blob format, mailbox addressing by HKDF over a pairwise shared
secret, the 30-day mailbox epoch, the rendezvous-secret enrolment, the handoff
mailbox for regeneration, and the blob expiry policy. All of it addressed a
relay that no longer exists.

One item is worth a second look if multichannel notification ever returns:
the ladder's **level 4 was a human relay with no cryptographic position**, and
levels 2-4 were accepted on the stated cost that SMS and voice providers learn
the timing of a recovery. That cost does not disappear in the ADR 0016
pipeline; it moves to whichever provider the owner configures.
