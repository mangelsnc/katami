---
status: accepted
date: 2026-10-24
deciders: [mangel]
consulted: []
informed: []
---

# Docker is the install path, and the owner is technical by self-selection

Answers [Q-020](../tasks/OPEN-QUESTIONS.md) (hosting for a non-technical
owner). Amends [ADR 0019](0019-rust-server-with-embedded-web-frontend.md)
`### How rule 3 is approached`, which left the install path undecided. It
supersedes nothing: [ADR 0003](0003-everything-in-containers.md) made
development containerised and this extends the same artefact to the owner's
install, which is what ADR 0003 anticipated.

## Context and Problem Statement

ADR 0018 names "a public HTTPS address and an always-on machine" the biggest
obstacle to contest rule 3, and ADR 0019 explicitly declines to solve rule 3,
leaving hosting guidance as open work. Q-020 asked whether that is an accepted
risk to document or a decision to take. It has to be settled before T-036 (the
install guide) can be written, because a guide that covers every hosting path
teaches none of them.

Decided on 2026-10-24: **the install path is a Docker image**, built through
`make` and started through `make`, in three commands simple enough that a
nine-year-old could run them without trouble. Every portability and deployment
problem is answered with Docker.

That Docker Desktop is itself a barrier for a non-technical person was raised
and **accepted as a cost**: the audience for a tool of this kind is assumed to
have a minimum of technical knowledge, and designing for someone with none is
like building a surgical robot a cat could use.

## Decision Drivers

* **The owner persona is technical by self-selection, and designing for a user
  who does not exist is worse than designing for the real one.** Somebody who
  sets out to split custody of their secrets across five people behind a
  cryptographic threshold has already decided what a key is, what a backup is
  and who they trust. That person installs Docker. Shaping the install around a
  hypothetical owner who would not choose this product in the first place costs
  real effort and buys nothing, and it would degrade the path the actual owner
  walks. This driver is the reason the decision does not hedge.
* **The heirs do not self-select** (see the constraint below). They are the one
  population in the system that is genuinely non-technical, and that is where
  ease of use has to be spent.
* Contest rule 3 and the judging criterion "ease of use", which outweighs
  technical quality, are judged partly on the owner's install path. Docker
  Desktop plus a terminal is a cost against that, carried deliberately.
* Contest rule 2: one artefact on Windows, macOS and GNU/Linux, verifiable, with
  a documented reproducible build.
* ADR 0003: nothing is installed on the host but the container runtime, and
  every command goes through `make`.
* ADR 0019: the artefact is already one container image holding one Rust binary.
  Nothing new has to be built to make it the install path.
* ~200 h of remaining budget: one install path that works, not three that are
  each half documented.

## Considered Options

* **A. Docker image, built and started through `make`**: the owner installs a
  container runtime and runs a short fixed sequence of `make` targets.
* **B. Native installers per platform** (`.msi`, `.dmg`, `.deb`): no runtime to
  install, a double-click install.
* **C. A one-line shell installer** (`curl … | sh`) that fetches a static
  binary and writes a service unit.
* **D. Document every path and recommend none**: the status quo ADR 0019 left.

## Decision Outcome

Chosen option: **A**.

**The owner's install is Docker, driven by `make`, and the project optimises
that path rather than apologising for it.** The owner persona is technical by
self-selection, so the install may assume a container runtime and a terminal.
That assumption is stated in the user documentation rather than discovered.

### What this decision fixes

* **The artefact the owner runs is the image of ADR 0019.** There is no second
  packaging. What the project verifies for rule 2 is what the owner runs.
* **The owner's path is three `make` targets**, the same three on all three
  operating systems, with no editing of compose files and no Docker commands
  typed by hand: **build the image, run the instance, stop it**. Each goes
  through `make` (house rule, ADR 0003), and the run step ends by telling the
  owner the address to open and what to do there. A command that succeeds
  silently and leaves the owner guessing fails this decision even if it exits
  zero. The exact target names are the implementing task's to settle against
  the names `make` already uses, and the user documentation's to teach.
* **Nothing but a container runtime, `make` and `git` is installed on the
  owner's machine.** No Rust toolchain, no Node, no database.

### The heirs install nothing — a constraint, not a preference

The owner chooses to run a server. **The heir who receives an unlock link on
the worst day of their life did not choose anything.** They may be elderly,
grieving, on a borrowed phone, and they will not read documentation.

**The heirs' path is a web page in a browser, with no install, no account and
no runtime.** This ADR fixes that as a constraint on every later design, not as
an aspiration: no future decision may put software, a download or a sign-up
between an heir and their unlock page. The self-selection argument above
applies to the owner and **only** to the owner, and it must never be borrowed
to justify friction for heirs.

That asymmetry is also the honest answer to rule 3. The population the rule
most protects — people pulled into this on somebody else's terms — needs a URL
and a share. The person who must install Docker chose to be an operator.

### What this decision does not solve: reachability

ADR 0018 names two obstacles together: running the software, and reaching it
over HTTPS from outside. **This decision solves the first and leaves the second
open.** It should not be read as closing both.

| Problem | Status after this ADR |
|---|---|
| Building the artefact on any of the three systems | **Solved**: one image, one `make` target, same on all three |
| Starting and stopping the instance | **Solved**: `make` targets over the image |
| Knowing where to go next once it is running | **Solved**: the sequence ends by printing the address and the next step |
| Reaching the instance from the internet over HTTPS | **Open**: still needs a public address, a certificate and a reverse proxy or tunnel |
| Keeping the machine always on | **Open**: unchanged by this ADR |
| Backing up the data directory | **Open**: documentation work (T-036) |

Reachability is a separate decision with genuinely different options (a rented
server with automatic certificates, a home machine behind a tunnel, a proxy the
owner already runs). Settling it here would bundle two choices that deserve
separate acceptance. Q-020 is answered for build and run; a successor question
carries reachability.

Until that is decided, the local path works end to end on `localhost`: an owner
can run the instance, create vaults and hold shares without any public address.
Only the check-in links and the heirs' unlock links need reachability, and that
is the part the documentation must be honest about.

### How rule 2 is met by one image

Rule 2 asks for cross-platform operation, verifiable binaries and a documented
reproducible build. ADR 0019 already answered the first two; this ADR fixes what
"reproducible" means in practice, so that it is a checkable claim and not a
word:

* **Pinned base image by digest.** The build references its base as
  `name@sha256:…`, never a moving tag. A tag can be repointed; a digest cannot.
* **Pinned toolchains.** The Rust version comes from `rust-toolchain.toml` and
  the Node version is pinned in the build image.
* **Locked dependency graphs.** Rust builds with `--locked` against
  `Cargo.lock`; the frontend installs with `npm ci` against
  `package-lock.json`. No resolution happens at build time.
* **Deterministic build inputs.** Timestamps come from `SOURCE_DATE_EPOCH`,
  build paths are remapped so no absolute path from the builder's machine is
  embedded, and the build does not consult the network for anything not already
  locked.
* **Proof by rebuilding, not by assertion.** `make verify-repro` (T-027) builds
  twice from a clean state and compares the two SHA-256 hashes. A build that
  claims reproducibility without two matching hashes has claimed nothing.

The same image runs natively on Linux and under Docker Desktop on Windows and
macOS. The risk that a jury reads rule 2 as asking for native binaries is
ADR 0019's and is not reopened here (Q-021).

> **Amendment of 2026-11-03 withdrawn on 2026-11-07.** The amendment recorded
> here said that
> [ADR 0025](0025-native-binaries-as-the-primary-distribution.md) made native
> binaries the primary distribution path, leaving this ADR's container install
> as a supported second one. **ADR 0025 was rejected on 2026-11-07**, deferring
> native packaging to a possible review in January 2027, so the
> amendment is void: **the image is once again the only artefact rule 2 is
> answered with**, and "one artefact to verify" is an argument this ADR may
> lean on again. Option B below is likewise rejected on its original grounds --
> ADR 0003 permits no build host outside a container, since the exception
> ADR 0025 proposed there was withdrawn with it.
>
> **What does not revert is the fact the organisers supplied.** Asked on
> 2026-11-03 how they read rule 2, they answered that it is preferable that
> Docker not be necessary. This ADR requires Docker, so that preference is
> **unmet, knowingly, as an accepted risk against an eliminatory rule**, and
> not an open question. Q-021 is closed on those terms.

### Consequences

* Good, because the owner runs exactly the artefact the project verifies, so
  rule 2's evidence and rule 3's install path are the same thing.
* Good, because the three operating systems share one path, one set of commands
  and one document, instead of three installers to build, sign and keep working.
* Good, because the heirs' constraint is now written down and can be violated
  visibly rather than eroded quietly.
* Good, because nothing lands on the owner's machine that `docker compose down`
  and deleting a directory does not remove.
* **Bad, because Docker Desktop plus a terminal is a real cost against rule 3
  and against the ease-of-use criterion, which outweighs technical quality.**
  This is accepted, not mitigated. A jury member who installs Docker Desktop to
  try the entry will feel it, and may score it down. The reason it is accepted
  is the first decision driver, and the entry should make that argument in its
  own words rather than let a jury conclude the project never noticed.
* Bad, because Docker Desktop's licence is not free for large commercial use.
  It does not affect an individual owner, and Podman or Colima are alternatives,
  but the documentation should not claim the runtime is unconditionally free.
* Bad, because **reachability remains the harder half of rule 3** and this
  decision does not touch it. Anyone reading only this ADR could believe
  self-hosting is now solved. It is not.
* Bad, because a container runtime on the owner's machine is a dependency the
  project does not control: a Docker Desktop release can break the install path
  without any change here.

### Confirmation

* The owner's path is driven by `make`: the targets exist and each one works
  from a clean checkout with only a container runtime installed, proved by the
  implementing task's DoD rather than by greping the Makefile for a name.
* The final command of the sequence prints the address to open and the next
  step, and a test asserts on that output.
* `make verify-repro` (T-027) passes: two clean builds, one hash.
* The user documentation states plainly that the owner needs a container
  runtime and a terminal, and that the heirs need neither.

## Pros and Cons of the Options

### A. Docker image driven by make

* Good, because it reuses the artefact ADR 0019 already requires.
* Good, because the build environment is the one ADR 0003 already pins, so
  reproducibility is inherited rather than rebuilt.
* Bad, because it requires a container runtime on the owner's machine.

### B. Native installers per platform

* Good, because it is the lowest-friction install for a non-technical owner,
  and the strongest answer to rule 3 as written.
* Bad, because a macOS build needs a macOS build host, which ADR 0003 does not
  allow, and signing on macOS and Windows needs paid certificates.
* Bad, because three artefacts to build, verify and reproduce instead of one,
  which weakens rule 2's evidence while strengthening rule 3's.
* Bad, because it does not remove the real obstacle: a service still has to run
  always and be reachable over HTTPS. The install gets easier; the hosting does
  not.

### C. One-line shell installer

* Good, because it is one command and needs no runtime.
* Bad, because `curl | sh` asks the user to execute an unreviewed remote script
  as a privileged user — an indefensible posture for a project whose subject is
  custody of secrets.
* Bad, because it has to grow per-platform service management, which is three
  implementations again.

### D. Document every path, recommend none

* Good, because it commits to nothing and cannot be wrong.
* Bad, because it is what the project already has, and it is why Q-020 was
  raised. A guide with four paths means none is tested and none is maintained.
* Bad, because T-036's manual criterion asks whether an owner can follow the
  guide alone, which a four-path guide cannot pass.

## More Information

The decision applies to the owner's install only. The heirs' path is fixed by
the constraint above and by ADR 0018.

Open after this ADR: reachability over HTTPS, tracked as a question for the
owner in `docs/tasks/OPEN-QUESTIONS.md` and needed before T-036 can be written
in full.

Related: ADR 0003, ADR 0017, ADR 0018, ADR 0019. Implemented by T-052.
