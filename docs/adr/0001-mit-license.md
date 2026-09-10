---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# MIT license for the whole project

## Context and Problem Statement

The #cryptograFREE rules require a permissive OSI-approved license (they
mention MIT or Apache 2.0) and that the submitted tool **stay public
irrevocably**, with a permanent mirror held by RootedCON. We have to pick one
and understand what it commits us to.

## Decision Drivers

* Contest rule 1: permissive OSI license, irrevocable publication
* The project is fully open source: nothing is held back, so the license does
  not need to carve anything out
* The chosen dependencies come from the RustCrypto ecosystem (MIT/Apache-2.0)

## Considered Options

* MIT
* Apache 2.0
* Dual license MIT OR Apache-2.0

## Decision Outcome

Chosen option: **MIT**, because it is the shortest and most understandable of
the three, with no patent or extended attribution clauses to slow down whoever
audits the submission. Compatible with every current dependency.

Apache 2.0 adds an explicit patent grant, which buys nothing in a project with
no patent portfolio and no corporate partners. Dual licensing is the idiom of
crates published on crates.io, not of an end-user application.

### Consequences

* Good, because a permissive licence lets anyone run, fork or build on the
  tool without asking, which is what "meant to outlive its author" requires.
* Good, because it is the license a jury recognises without reading it.
* Bad, because anyone can take the code and close a derivative product without
  giving anything back. Accepted: that is the price of meeting rule 1.
* **Irreversible in practice:** whatever is published under MIT and lands in
  the RootedCON mirror cannot be withdrawn. See ADR 0007 for the boundary of
  what gets published.

### Confirmation

`LICENSE` at the repository root and `license = "MIT"` in the Cargo workspace.
Checkable with `make check-license`.
