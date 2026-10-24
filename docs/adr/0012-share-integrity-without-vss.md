---
status: accepted
date: 2026-09-09
deciders: [mangel]
consulted: []
informed: []
---

# Share integrity by commitment, not verifiable secret sharing

## Context and Problem Statement

ADR 0009 chose `vsss-rs` over `sharks` with one decisive argument: the library
ships Feldman VSS, which the next task would need to verify a share without
reconstructing the secret. **That argument does not hold**, and this ADR
records why and what we do instead.

Verified in the source of `vsss-rs` 6.0.1:

* `Gf256::split_bytes` / `combine_bytes` — the API we use (ADR 0009) — expose
  no verification function. The only candidate, `Gf256::are_shares_valid`, is
  private and checks nothing cryptographic: that there are at least two shares,
  that a share is at least two bytes, and that all shares have equal length.
* `Feldman<S, V>` requires `V: ShareVerifier<S>`, and every concrete verifier
  is `ValueGroup<G: Group + GroupEncoding>` — an elliptic-curve group element.
  The trait needs `Mul<S::Identifier>` and `Neg`, and the commitments are curve
  points.

Feldman and the GF(256) byte API are therefore **mutually exclusive** in this
library. This is not a packaging accident: Feldman commits to polynomial
coefficients as `g^a_i` in a group where the discrete logarithm is hard.
GF(256) has 256 elements — there is no hard discrete log to hide a coefficient
in. Feldman over GF(256) is not an unimplemented feature, it is meaningless.

So the choice is not "which API of `vsss-rs`" but **what property years-long
custody actually requires**.

## Decision Drivers

* The real threat is **years-long custody**: a custodian must check their own
  share, alone, without the group and without reconstructing, and learn whether
  it is still the share for this split.
* **The dealer is the secret's owner, on their own machine.** There is no
  mutually-distrusting-parties setting and no distributed key generation.
* ADR 0004: never implement our own cryptography — orchestrate audited
  primitives.
* Criterion 2 (ease of use) outranks criterion 3 (technical quality). Whatever a
  custodian must keep for years has to be something a non-technical person can
  keep.
* T-003 is `done` and verified. Rewriting its internals is a real cost.

## Considered Options

* **A.** Move sharing to the prime-field API and use real Feldman VSS.
* **B.** Keep GF(256) and add a keyed MAC over each share.
* **C.** Keep GF(256) and bind each share to a **public hash commitment**
  computed with an audited hash, carried in a per-split manifest.

## Decision Outcome

Chosen option: **C — a public hash commitment per share, plus a split
identifier**, both computed with SHA-256 from the already-audited `sha2`
dependency.

Concretely, at split time the tool computes for each share a commitment
`SHA-256(enc(domain_label, split_id, participant_id, share_bytes))` and a
`split_id` derived from the ordered set of commitments. `enc` frames each field
with its length before hashing, so two different field tuples cannot produce
the same byte string — the notation matters, because the unframed form would
let `("ab", "c")` and `("a", "bc")` collide. That framing is what
`crates/core/src/integrity.rs` implements and
`framing_prevents_digest_collisions` guards. A custodian's share
travels with its own commitment; verification recomputes the hash over the
share material they hold and compares it in constant time. Nothing secret is
involved, so nothing secret has to be stored to verify.

**Scope decision, stated explicitly: defending against a malicious dealer is
out of scope.** The dealer is the owner splitting their own secret on their own
machine. An owner who wants recovery to fail does not need inconsistent shares
— they can decline to run the tool, or destroy the shares. Feldman defends the
dealer position against an adversary that does not exist in this product. What
does exist, and what the plan names, is **bit rot, transcription error, a stale
share from a previous split, and tampering by whoever gained access to the
custodian's copy**. That is what C detects.

### Why this is orchestration and not inventing a scheme

The task rightly asks whether this brushes against ADR 0004. Two distinctions
settle it:

* **It is a commitment, not a MAC.** The MAC framing is what creates the "where
  does the key live?" problem — and the answer, correctly, is that a key
  travelling with the share protects nothing. A commitment to a value needs
  **no key at all**: its binding comes from collision resistance, not secrecy.
  Removing the key removes the whole key-custody question.
* **The construction is not novel.** Hashing a value to a length-prefixed,
  domain-separated commitment and comparing in constant time is the standard
  use of a hash function, not a new primitive. We implement no finite-field
  arithmetic, no polynomial commitment, no group operation. The security
  property claimed is exactly the one SHA-256 provides and no more.

Where it *would* violate ADR 0004 is if we claimed it were VSS. It is not, and
we say so in the same breath as we ship it.

### What C does not give

Stated plainly, because ADR 0004 requires being explicit about what is not
verified:

* It does **not** prove the shares are consistent with one another, so it does
  not prove the set reconstructs the intended secret. Only reconstruction, or
  real VSS, proves that.
* It does **not** detect a dealer who commits honestly to shares of the *wrong*
  secret.
* A tamperer holding a share **and** its commitment can replace both
  consistently. What defeats that is the `split_id`, which the owner records
  independently and can read out to a custodian: substituting the pair changes
  the commitment set, so it no longer matches the `split_id` the owner holds.
  This bounds the attack rather than eliminating it, and the documentation must
  say so.

### Consequences

* Good, because T-003's sharing logic is untouched: `split_bytes` /
  `combine_bytes` and the reconstruction tests stay exactly as verified.
* Good, because a custodian verifies with **only their own share** — no group,
  no reconstruction, no network, no curve arithmetic.
* Good, because what a custodian keeps stays small and printable: a share plus
  a hash, not a vector of curve points. This is criterion 2 territory.
* Good, because it detects the failure that actually kills five-year custody —
  a share that quietly stopped being the share for this split.
* Bad, because it is **not** VSS, and calling it VSS would be a lie to the
  jury. The share format, the rustdoc and the user documentation must name the
  property precisely: integrity and freshness, not verifiable secret sharing.
* Bad, because the `Share` struct gains fields and the format version rises, so
  shares from the current format need regenerating. Acceptable: no share has
  been distributed to a real custodian yet.
* Bad, because the owner has one more thing to keep — the `split_id`. Mitigated
  by making it short and by putting it on the printable kit.

### Confirmation

The share integrity module uses `sha2` and `subtle`, and implements no field
arithmetic of its own:

```sh
grep -qE '^sha2' crates/core/Cargo.toml
```

Verification must reject an altered share **without** reconstructing: the tests
in `crates/core/tests/integrity.rs` check that a valid share verifies from
itself alone, that flipping any byte of the material is detected, that a share
from a different split is rejected, and that verification never calls
`combine`. See the T-004 DoD.

The claim boundary is checked by command over the engine sources:
`crates/core/tests/claim_boundary.rs` fails if any file under `crates/core/src`
or `crates/store/src` contains "verifiable secret sharing" or "dishonest
dealer" outside the exact sentences that deny the claim, and fails again if one
of those denials is removed. It reads no grammar, so a mention that in fact
denies the claim also fails until a person adds it to the test's sanctioned
list verbatim, having judged it. Prose outside those two directories — the
ADRs, the user documentation — remains a matter of review.

## Pros and Cons of the Options

### A. Prime-field API with real Feldman VSS

* Good, because it is genuine VSS from an audited library: commitments,
  verification without reconstruction, and detection of an inconsistent share
  in isolation.
* Good, because it would defend against a malicious dealer — the one property C
  gives up.
* Bad, because that property has no adversary here: the dealer is the owner, on
  their own machine, splitting their own secret.
* Bad, because it rewrites the internals of a `done`, verified task, and the
  share format with it.
* Bad, because the secret must be encoded into field elements. A 32-byte key
  fits one 256-bit scalar, but the vault must split arbitrary-length secrets,
  which forces chunking — hand-written framing over a cryptographic API, which
  is exactly the class of code ADR 0004 wants us to avoid writing.
* Bad, because every custodian must then hold a commitment vector of `k` curve
  points and keep it for years. Against criterion 2, this is the worst option
  on the table.

### B. Keyed MAC over each share

* Good, because it is cheap and leaves T-003 intact.
* Bad, because the key has nowhere to live. Travelling with the share it
  protects nothing; held only by the owner it cannot be checked by the
  custodian alone, which is the entire requirement.
* Bad, because it buys nothing over C: against a tamperer without the key a
  keyless commitment is already sufficient, and the key only adds a secret to
  manage.

### C. Public hash commitment per share (chosen)

* Good, because verification needs nothing secret, so a custodian can do it
  alone, forever, offline.
* Good, because it leaves the audited sharing untouched and adds no new
  cryptographic dependency.
* Good, because the artefact a human keeps stays printable.
* Bad, because it proves integrity and freshness only — not consistency of the
  share set, and not dealer honesty.

## More Information

* Corrects ADR **0009**. That ADR's decisive factor — "it includes `feldman`
  and `pedersen`, the VSS schemes T-004 needs" — is **wrong for the API we
  chose**, and this ADR supersedes that reasoning. Note the conclusion of 0009
  survives: `vsss-rs` is still the right dependency on maintenance, adoption
  and licensing, and `sharks`'s five-year silence is still disqualifying. Only
  the *justification* changes, so 0009 stays `accepted` rather than
  `superseded` — but the Feldman claim in it must be corrected, which T-007
  already carries in its scope.
* Related: ADR 0004 (audited primitives only), ADR 0007 (offline core).
* Feldman VSS, for the record of what we are declining:
  <https://www.cs.umd.edu/~gasarch/TOPICS/secretsharing/feldmanVSS.pdf>
* Implemented by T-004; the format change it implies is T-009.
