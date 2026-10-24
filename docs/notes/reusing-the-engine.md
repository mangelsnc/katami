# Reusing the engine in other projects — an assessment, not a decision

The owner said on 2026-10-24 that other cryptograFREE entries will need the
cryptographic engine, and that copy-and-paste is an option he would rather
avoid. Nothing is decided here. This records what is already true, what the
options cost, and what would have to be settled before any of them.

## What is already true, and it is most of the work

`crates/core` is reusable today, by construction rather than by luck:

* **It depends on nothing of Eternia.** `eternia-store` depends on it; it
  depends on neither `store` nor `server`.
* **It cannot acquire network dependencies.** `make check-no-network`
  enforces that, and T-025's DoD proved the guard bites by putting `tokio`
  into its manifest and watching the check fail.
* **Its claim boundary is held by a test**, not by discipline.
  `crates/core/tests/claim_boundary.rs` fails if any engine file describes
  the scheme as verifiable secret sharing or as a defence against a dishonest
  dealer (ADR 0012), with the sanctioned denials pinned as literal sentences.
* **Its figures are derived, not asserted.** `crates/store/tests/claims.rs`
  resolves every bit-count in a doc comment against the constant that
  produces it, and refuses a figure it cannot derive rather than skipping it.
* **It is verified against official test vectors** (RFC 5869, RFC 9106,
  NIST SP 800-38D), not only against itself.
* Mutation testing of the engine is required as of ADR 0020.

So the question is distribution and ownership, not quality.

## Who the consumers are, as of 2026-10-24

Three entries sit beside each other under `Workspace/cryptografree/`:

* **eternia** — the engine's home. Finished and verified.
* **dead-drop** — passing files between devices with no internet, no cables
  and no Bluetooth: screen and camera only. It has its own Makefile, docs and
  git history, and no task harness. Whether it needs this engine is unknown;
  its problem is transport, and the overlap may be only the primitives.
* **cryptodrive** — in design. Today it holds a `CLAUDE.md` copied from the
  parent directory and an empty `docs/`. No code, so no dependency yet.

That matters for timing: **there is no second consumer yet**. Nothing is
being copy-and-pasted today, and the decision below can wait until a project
actually reaches for the engine. What would be expensive is deciding after
two copies exist and have each been edited.

It also matters for scope. An entry whose problem is transport may need only
`keys.rs` and `vault.rs` — the derivation and the authenticated encryption —
and not `threshold.rs` or `integrity.rs` at all. If that is the shape of the
demand, the public API question below gets easier: a narrow surface is easier
to promise than the whole engine.

## The options

**Copy the directory.** Works immediately, costs nothing today, and diverges
the moment one project fixes something. The second copy is where the entropy
defect of T-045 would have survived in one project after being fixed in the
other. It also multiplies the audit surface: a jury reviewing two entries
reviews two engines.

**A git dependency.** `eternia-core = { git = "…", rev = "…" }` in each
project's `Cargo.toml`. No publication, reversible, and the `rev` pin makes
each consumer's version explicit. The cost is that every consumer must bump
the rev by hand to receive a fix, and the engine's git history becomes a
public interface of sorts.

**A published crate.** `cargo publish` to crates.io. The cleanest to consume
and the only option that gives real versioning. It is also **irreversible** —
a published version can be yanked but never deleted — which makes it a
sibling of ADR 0001's decision that publication cannot be withdrawn. It would
need the crate name settled, a licence header per file, and a public API
decided deliberately rather than inherited.

**A workspace that holds several entries.** Only sensible if the projects
share a release cadence, which they do not: each is a separate contest entry
with its own deadline.

## What would have to be settled first, whichever is chosen

1. **What is public API.** `crates/core` exposes what Eternia happens to
   need. The moment another project depends on it, changing a signature
   breaks them. That means deciding which types and functions are the
   contract, and marking the rest.
2. **Versioning.** Today the crate is `0.1.0` and nothing depends on it, so
   the number means nothing. With consumers it becomes a promise.
3. **Who decides when two consumers disagree.** The engine's design is
   shaped by Eternia's threat model (ADR 0012, ADR 0015). Another project may
   want a property Eternia deliberately does not provide, and the answer has
   to be "no" rather than a quiet widening.
4. **Whether the claim boundary travels.** `claim_boundary.rs` hardcodes
   `["core", "store"]`. A consumer that writes "verifiable secret sharing" in
   its own README would not be caught by anything here, and the ADR 0012
   boundary is a property of the scheme, not of this repository.

## A recommendation, for when it is time

A git dependency pinned by `rev` is the cheapest honest step: it removes the
copy, it makes each consumer's version visible, and it is reversible. It also
forces decision 1 — what is public API — without forcing decision 2, which is
the one that cannot be undone. Publishing can follow once a second project
has actually consumed it and the interface has survived contact.

Doing nothing is also defensible until a second project genuinely needs it.
Copy-and-paste is only a trap once both copies have been edited.
