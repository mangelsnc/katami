---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# vsss-rs for threshold sharing

## Context and Problem Statement

ADR 0004 forbids implementing our own cryptography, and Shamir sharing is the
textbook case: the algorithm fits in twenty lines and **is easy to get wrong**
(finite-field arithmetic, side-channel leaks during interpolation). We have to
choose a library.

The secret being shared is a byte string, so the sharing has to work over bytes
rather than force the secret into field elements of a fixed size. The library
will hold a cryptographic dependency for years, so how it is maintained,
licensed and reviewed matters as much as what it computes.

Share verification without reconstructing the secret is a separate question,
settled in ADR 0012, and it is **not** a property this choice can supply: see
Consequences.

## Decision Drivers

* License compatible with MIT (ADR 0001)
* Actively maintained: the tool has to last years
* Broad adoption, so the code has had many eyes on it
* Shares a byte string directly, without imposing a field element's size
* The secret being shared is a 32-byte symmetric key

## Considered Options

* `vsss-rs`
* `sharks`
* `sss-rs`

## Decision Outcome

Chosen option: **`vsss-rs` 6.0**.

Figures checked on 2026-09-09: 1,794,868 downloads, last updated 2026-07-31,
license `Apache-2.0 OR MIT`.

Decisive factor: **it is the only candidate that is both currently maintained
and widely adopted**, under a license compatible with ADR 0001. For a
cryptographic dependency meant to outlive the contest, that is sufficient on
its own. `sharks` fails it outright — its last release is from 2021-03-14, five
years of silence on a crypto crate — and `sss-rs`, though maintained, has two
orders of magnitude fewer downloads, so far fewer eyes on the code.

We use the **GF(256)** API (`Gf256::split_bytes` / `combine_bytes`), not the
generic one over prime fields: the secret is a byte string, and GF(256) shares
it byte by byte without imposing the size of an elliptic-curve scalar.

### Consequences

* Good, because the cryptographic risk stays in code reviewed by specialists.
* Good, because `zeroize` and `serde` are among its default features,
  consistent with how the core handles sensitive material.
* Neutral, because this choice supplies **no** share verification. The library
  also ships VSS schemes, but they are unreachable from the GF(256) API and
  meaningless over it: such schemes commit to polynomial coefficients in a
  group where the discrete logarithm is hard, and a 256-element field has no
  hard discrete log to hide a coefficient in. No library version and no
  byte-oriented alternative changes that. How a custodian checks a share
  without reconstructing the secret is decided in
  [ADR 0012](0012-share-integrity-without-vss.md): a public hash commitment per
  share, built on `sha2`.
* Bad, because it drags in a large dependency tree (elliptic curves, `sha3`) of
  which only part is used. Acceptable, but it is a real cost bought for
  maintenance and adoption alone, not for any extra capability we use.
* Bad, because GF(256) caps participants at **255**. Irrelevant for the use
  case — nobody splits a secret among 255 custodians — but it has to be
  validated with a clear error instead of failing somewhere inside.

### Confirmation

`grep -qE '^(vsss-rs|sharks|shamir)' crates/core/Cargo.toml` (criterion 4 of
the T-003 DoD).

The tests in `crates/core/tests/threshold.rs` check the properties of the
scheme, not the library: that any k shares reconstruct, that k-1 reveal
nothing, and that shares survive serialisation.

## Pros and Cons of the Options

### sharks

* Good, because it is small with minimal dependencies.
* Bad, because **its last release is from 2021-03-14**: five years without
  maintenance on a cryptographic dependency. On its own this is disqualifying.

### sss-rs

* Good, because it is maintained (2025-04-27) and MIT licensed.
* Bad, because adoption is far lower (35,465 downloads), which means fewer eyes
  on the code.

## More Information

* Corrected by [ADR 0012](0012-share-integrity-without-vss.md), which replaced
  an earlier justification for this choice that rested on the library's VSS
  schemes. The outcome is unchanged — `vsss-rs` over GF(256) — so this ADR
  stays `accepted`; only the reasoning above was rewritten.
* Related: ADR 0001 (license), ADR 0004 (audited primitives only).
