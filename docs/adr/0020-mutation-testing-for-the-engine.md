---
status: accepted
date: 2026-10-19
deciders: [mangel]
consulted: []
informed: []
---

# Mutation testing is required of the cryptographic engine, on its own cadence

## Context and Problem Statement

The cryptographic engine — `crates/core` and `crates/store` — is where a silent
defect is worst: a test suite can be green while the property it claims to
prove has been removed. This is not hypothetical here. The T-023 verifier
mutated the delivered store by hand and found four mutations that every one of
the seven tests survived, one of which (`Verifier::matches` comparing only the
first byte) is a complete bypass of the destruction gate, brute-forced on the
second guess.

Hand-written mutation criteria in task DoDs catch the properties someone
thought of. They do not, and cannot, map what nobody thought of. A tool can:
`cargo-mutants` (MIT, 27.1.0, minimum Rust 1.88 against the project's pinned
1.90) enumerates mutations mechanically and reports which survive.

Two questions follow, and they are separate. **How often is it run?** and **is
its result required or merely informative?** Conflating them is how a project
either makes its normal cycle unusable or lets a one-off audit decay into
nothing.

## Decision Drivers

* The engine is the part of the product whose failure is unrecoverable and
  silent. Everything else fails loudly.
* Without an external audit, the project claims no strong guarantees. Mutation
  coverage is evidence the project can produce for itself.
* A full mutation run is minutes to tens of minutes per crate. `make check`
  runs many times a day and must stay fast, or it stops being run.
* Nothing is installed on the developer's machine (ADR 0003).
* A baseline file that records accepted survivors decays into a file nobody
  reads the moment it is allowed to grow without a reason attached.

## Considered Options

* **A.** `cargo-mutants` available as `make mutants`, findings triaged by hand,
  nothing enforced between runs.
* **B.** Mutation testing inside `make check`.
* **C.** `make mutants` as the audit tool, plus a separate enforced gate
  `make mutants-gate` over the engine crates, whose accepted survivors are
  recorded one per line with a reason, and which fails when a survivor appears
  that is not in that list.

## Decision Outcome

Chosen option: **C**.

Option B is rejected by the owner's standing decision: every task would pay
minutes of compute for a signal it mostly does not need, and the predictable
outcome is that someone silences the tool rather than waits for it. That
decision is about **cadence** and does not settle whether the coverage is
required.

Option A is rejected because a one-off audit decays. The map it produces is
true on the day it is produced and says nothing the day after.

Option C separates the two concerns:

* **`make mutants`** is the audit. It is scoped to a crate (`make mutants
  P=store`) because a workspace run is slow, it is run when a component is
  closed or periodically, and its survivors are **findings to triage, not an
  automatic failure**. Some survivors are genuinely uninteresting; the triage
  is where that judgement is made.
* **`make mutants-gate`** is the requirement. It runs over `crates/core` and
  `crates/store` only, and it fails when the set of surviving mutants is not a
  subset of `docs/mutants-accepted.txt`. It is **not** part of `make check`
  and is not expected to be run on every task. It is the command that makes
  "the engine has mutation coverage" a property the project can be held to
  rather than a thing someone did once.

### On the baseline file becoming a file nobody updates

That risk is real and it is the main cost of this decision. Three things are
meant to hold it off, and they should be judged on whether they do:

1. **Every line carries a reason.** A survivor without a justification is not
   accepted; the format requires the mutant's text and why it is tolerable
   (e.g. a `Debug` impl, a trivially unobservable rendering choice). A line
   nobody can justify is a line that should become a test instead.
2. **The gate fails on a survivor not in the file**, so the file cannot silently
   drift *behind* the code. It can only drift by someone adding a line.
3. **The file may never contain a mutant in a security-relevant path** —
   constant-time comparison, associated data, salt generation, key derivation,
   threshold validation. Those are closed with a test or the gate stays red.

Rule 3 is the one that matters. Rules 1 and 2 make the file honest; rule 3
makes it bounded.

**The prose above is the rule; it is not the enforced list.** What the gate
actually refuses is an enumeration in `scripts/check_mutants_accepted.py`,
held by a test (T-043). Read the script, not this paragraph, to know which
paths are closed today. The two are not guaranteed to agree: T-041's
verification found the enumeration missing data-key handling and secret
reconstruction, so a mutant sealing every vault under an all-zero data key
could have been accepted with a one-word reason while the check exited zero.

The list lives in code rather than here by the owner's decision of 2026-10-25
(Q-029). The rule is the governed thing and does not change; its enumeration
grows with every new engine file, and a list that costs an acceptance cycle to
extend is a list that stays out of date — which is worse than none, because an
incomplete sensitive-path list reads as coverage.

### Hand-written mutation criteria stay

Finding a survivor with a tool and writing a criterion against it are not the
same act. The criterion records **why the property matters**, in the task that
introduced it, where a future reader looking at a security property will find
it. The tool's output is a list of diffs with no intent attached.

So the two coexist deliberately: the tool finds what nobody thought of, and the
hand-written criterion states what the project meant.

### Consequences

* Good, because the engine's mutation coverage is a requirement with a command
  behind it rather than an intention.
* Good, because `make check` stays as fast as it is today.
* Good, because scoping to a crate keeps an audit run affordable.
* Bad, because a gate that is not in `make check` is a gate someone can forget
  to run. It is expected to run when an engine crate is closed and in CI on a
  schedule; neither is enforced by this ADR.
* Bad, because the accepted-survivors file is maintenance nobody enjoys. The
  three rules above are the mitigation and they may prove insufficient.
* Bad, because `cargo-mutants` is a build-time dependency fetched into the dev
  image, which lengthens the image build.

### Confirmation

`make mutants P=core` and `make mutants P=store` produce a survivor map.
`make mutants-gate` exits non-zero when a surviving mutant in `crates/core` or
`crates/store` is absent from `docs/mutants-accepted.txt`. Deleting a line from
that file while the corresponding survivor still exists must turn the gate red.

## Pros and Cons of the Options

### A. Audit tool only, nothing enforced

* Good, because it is the cheapest to build and carries no maintenance.
* Good, because it never blocks anyone.
* Bad, because the coverage it measures decays silently from the day it is
  measured, which is exactly the failure mode the engine cannot afford.

### B. Mutation testing inside `make check`

* Good, because it cannot be forgotten.
* Bad, because it adds minutes to every task's inner loop, and the predictable
  response is to silence it.
* Bad, because most tasks do not touch the engine at all.

### C. Audit target plus a separate enforced gate

* Good, because cadence and requirement are decided separately, which is what
  the two questions actually are.
* Good, because the gate's scope is the engine, where the cost is justified.
* Bad, because it introduces a file that has to be kept honest by people.

## More Information

* `cargo-mutants`: `github.com/sourcefrog/cargo-mutants`, MIT, 27.1.0,
  last updated 2026-06-02, minimum Rust 1.88. Exit code 2 means surviving
  mutants; `mutants.out/missed.txt` lists them.
* ADR 0003 (everything in containers) constrains how the tool is made
  available.
* ADR 0004 (never implement your own cryptography): mutation testing is how
  the project checks that the orchestration of audited primitives still does
  what it claims.
* T-041, T-042 and T-043 implement this decision.
