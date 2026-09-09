---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Never write our own cryptography

## Context and Problem Statement

The product is a tool for holding secrets in custody. A cryptographic mistake
here is not a bug: it is the total loss of the property the user came for. We
have to decide what gets implemented and what gets borrowed.

## Decision Drivers

* No external audit available (there is no budget for one)
* The developer is learning applied cryptography, not fluent in it yet
* Shamir Secret Sharing is a trivial algorithm to write and **easy to write
  wrong** (finite-field arithmetic, side-channel leaks)

## Considered Options

* Orchestrate primitives from audited, maintained libraries only
* Implement the primitives as a learning exercise, with exhaustive tests

## Decision Outcome

Chosen option: **orchestrate audited primitives**. A cryptographic primitive
is never implemented in this project.

Concretely: Argon2id, HKDF-SHA256 and AES-256-GCM from the RustCrypto
ecosystem; and for threshold sharing, an existing library instead of our own
Shamir.

### Consequences

* Good, because the cryptographic risk moves to code that specialists have
  actually reviewed.
* Good, because it lets us tell the jury honestly what is audited and what is
  not.
* Bad, because less cryptography gets learned than by implementing it. Offset
  by studying the primitives and writing the tests against official vectors,
  without loading the risk onto the product.
* Bad, because we depend on the health of those libraries. Acceptable: they are
  the most widely used in the ecosystem.

### Confirmation

Every primitive comes from a dependency declared in `Cargo.toml`.
Correctness is checked against **official test vectors**, not only against
itself: RFC 5869 (HKDF), RFC 9106 (Argon2id), NIST CAVP (AES-GCM). See
`crates/core/tests/vectors.rs`. A system can be perfectly self-consistent and
still be wrong.

Applied corollary: subkeys are derived with **HKDF-SHA256**, never with a bare
`sha256(master_key || label)`. Hashing a key concatenated with a label is not
a key derivation function — it inherits the hash's length-extension behaviour
and gives no domain separation guarantee. HKDF is the construction designed
for exactly this, and it is the one used.

## More Information

Without an external audit, no strong guarantees are claimed in the
documentation. We are explicit about what has not been verified by third
parties.
