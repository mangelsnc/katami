---
status: superseded by 0019
date: 2026-09-09
deciders: [mangel]
---

# Tauri + Rust as the client stack

> **Supersession pending (2026-10-18).** The owner decided on 2026-10-18 that
> there is no desktop application: Eternia is a web application each owner
> hosts. Tauri has no role left. [ADR
> 0019](0019-rust-server-with-embedded-web-frontend.md) (proposed) supersedes
> this decision. This status changes to `superseded by 0019` when ADR 0019 is
> accepted; until then the text below is kept as written and no longer describes
> the direction of the project.

## Context and Problem Statement

The contest requires the tool to run on Windows, macOS and GNU/Linux with
**verifiable binaries and a reproducible build**, and it weighs ease of use for
a non-technical audience above technical quality. We need a stack that serves
both criteria at once.

## Decision Drivers

* Rule 2: all three operating systems, documented reproducible build
* Criterion 2 (usability) weighs more than criterion 3 (technical quality)
* Criterion 5: binary verifiability
* The developer is strong in web frontend and has **no prior Rust experience**
* ~200 h total budget

## Considered Options

* Tauri (Rust + web frontend)
* Native Rust with egui or iced
* Go + Wails or Fyne
* Electron

## Decision Outcome

Chosen option: **Tauri**.

The lack of Rust experience is a smaller barrier here than it looks, because no
cryptography gets written: audited libraries are orchestrated instead (see ADR
0004). The frontend is web, which is where the existing skill is and where
criterion 2 is won.

### Consequences

* Good, because the binaries are small and a reproducible build is feasible
  (criterion 5).
* Good, because the RustCrypto ecosystem covers every primitive needed with
  maintained implementations.
* Bad, because there is a Rust learning curve. Mitigated by building the core
  first, with tests, so the curve lands at the start of the project.
* Bad, because Tauri depends on the system webview, which varies across
  operating systems. All three have to be tested for real, not assumed to be at
  parity.

### Confirmation

**Not yet confirmable.** `make build-all` and `make verify-repro` are the
targets this decision will be measured by, and neither exists: nothing in the
project builds a binary yet, so there is nothing to compare. Until they do, the
cross-platform and reproducibility claims of contest rule 2 rest on the choice
of stack alone, which is an argument rather than evidence.

`make check` does confirm the part that is real today: the toolchain is pinned
(`rust-toolchain.toml`) and the whole build runs in a container (ADR 0003), so
the inputs are deterministic even though no output is yet produced.

## Pros and Cons of the Options

### Native Rust (egui/iced)

* Good, because there is no webview: maximum verifiability, smaller surface.
* Bad, because polishing the UI costs far more, and that polish **is**
  criterion 2.

### Go + Wails

* Good, because cross-compiling to all three operating systems is trivial.
* Bad, because its reproducible-build story and its verifiable secret sharing
  ecosystem are weaker than Rust's.

### Electron

* Good, because it is the fastest route to a polished UI.
* Bad, because the binaries are huge and the verifiability argument in front of
  the jury gets much weaker.
