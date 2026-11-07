---
status: rejected
date: 2026-11-03
decided: 2026-11-07
deciders: [mangel]
consulted: [cryptograFREE organisers]
informed: []
---

# Native binaries are the primary distribution path, and Docker stays a supported option

> **Rejected by the owner on 2026-11-07.** Their words: *"Q-38/Q-39 y ADR-025
> quedan descartados, si es necesario ya lo replantearemos en Enero."* Native
> packaging is deferred; it may be revisited in **January 2027**. Earlier the
> same day the owner set the working rule it rests on: *"El empaquetado nativo
> lo vamos a dejar como tarea final, de momento tiramos todavia con docker
> hasta el final."*
>
> **Docker remains the working and the shipping path.** [ADR 0019](0019-rust-server-with-embedded-web-frontend.md)
> and [ADR 0022](0022-docker-as-the-install-path.md) revert to being the
> operative answer to contest rule 2, and the amendment notes this ADR placed
> in [ADR 0003](0003-everything-in-containers.md), 0019 and 0022 are withdrawn
> there. Nothing in those three is amended by this document any more.
>
> **The organisers' stated preference of 2026-11-03 -- that it is preferable
> Docker not be necessary -- therefore stands unmet.** That is now a known and
> accepted risk against eliminatory rule 2, carried deliberately, not an open
> question.
>
> The document is kept in place with its reasoning intact: the record shows
> what was decided and why, not only the latest state. Everything below this
> banner is the proposal as it stood on 2026-11-03, except that its invented
> time estimates have been removed (the owner on 2026-11-07: *"Puedes dejar de
> hacer estimaciones de tiempo, no son necesarias."*). Read it as the case for
> native packaging, to be re-argued in January if it is re-opened.

Amends [ADR 0003](0003-everything-in-containers.md) (`### Consequences`, and the
rule that nothing is built outside a container),
[ADR 0019](0019-rust-server-with-embedded-web-frontend.md)
(`### How rule 2 is met`, including the owner's recorded decision of 2026-10-19,
which this ADR supersedes) and
[ADR 0022](0022-docker-as-the-install-path.md)
(`### How rule 2 is met by one image`). None of the three is superseded: the
container still builds the project, the server is still one Rust binary with the
frontend embedded, and `docker compose up` is still a supported way to run an
instance. What changes is which artefact the entry leads with, and what the
project is therefore obliged to build.

## Context and Problem Statement

ADR 0019 answered contest rule 2 -- "Windows, macOS and GNU/Linux, with
verifiable binaries and a documented reproducible build" -- with one container
image: the same image runs natively on Linux and under Docker Desktop on the
other two. It recorded the risk that a jury would read rule 2 as asking for
native binaries, and the owner's decision of 2026-10-19 was to accept that risk
and not ask the organisers. ADR 0022 built the owner's install path on top of
that image and explicitly declined to reopen the question (Q-021).

**The owner asked the organisers anyway, and on 2026-11-03 they answered: it is
preferable that Docker not be necessary.** That is not a jury-reading risk any
more. It is a soft requirement from the body that judges the entry, bearing on
the criterion it weighs second-heaviest, ease of use. ADR 0019 closed with "If
native binaries become necessary, that is a new decision." They are necessary.
This is that decision.

The blocker ADR 0019 named is real and unchanged: a macOS binary cannot be built
in a Linux container, because Apple's SDK licence does not permit it, so it
needs a macOS build host -- which ADR 0003 ("nothing installed on the
developer's machine, everything in containers") does not allow. The question
this ADR settles is therefore not only *whether* to ship native binaries but
*where the macOS one is built*, and what else native packaging drags in.

## Two facts this decision rests on, verified in the repository on 2026-11-03

These are stated rather than assumed, because both were easy to get wrong.

1. **There is no CI.** `.github/workflows/` does not exist. `make ci` and
   `make pr-status` query GitHub through `gh`, but nothing has ever run there.
   Adding a macOS runner is not "one more job on the existing pipeline" -- it is
   standing continuous integration up from nothing, including the Linux and
   Windows jobs that do not exist either.
2. **`make verify-repro` proves local determinism, not third-party
   reproducibility.** It runs `scripts/verify_repro.sh` (Makefile:108), which
   builds the binary twice from a clean state **on the same machine** and
   compares the two hashes. That is a real and useful property, and it is not
   the property contest criterion 5 asks for, which is that a third party's
   build matches the owner's. With one artefact built in one pinned container
   that gap was narrow enough to leave alone. With three platforms, three
   toolchains and a build host nobody in the project controls, it stops being
   theoretical: a macOS runner's SDK, linker and system libraries are inputs the
   project does not pin, and two builds on two different runners may legitimately
   differ.

## Decision Drivers

* The organisers' stated preference that Docker not be necessary (2026-11-03)
* Rule 2 is eliminatory; ease of use is the second-heaviest judging criterion
  and outweighs technical quality
* ADR 0003's real requirement: **the developer's own machine stays clean**. Its
  stated means (containers) is what a macOS build breaks, not its purpose
* Criterion 5 asks a third party to be able to verify, which argues against any
  build host that is private to the owner
* The February budget is finite and already committed

## Considered Options

* **A. Build the macOS binary on a GitHub Actions macOS runner**, Linux and
  Windows in the existing container, all three published with hashes
* **B. Build the macOS binary on the owner's own Mac**
* **C. Ship macOS through Docker only**, native binaries for Linux and Windows

## Decision Outcome

Chosen option: **A -- build the macOS binary on a GitHub Actions macOS runner.**
The owner chose this on 2026-11-03 from the three options above.

Concretely, and bounding what this ADR commits the project to:

* **Native binaries become the primary distribution path.** The entry's
  documentation leads with "download the binary for your system"; the container
  becomes the second path, for owners who prefer it or who already run Docker.
* **Three binaries.** Linux and Windows are built in the pinned build container
  ADR 0003 already defines (Linux is the image payload today; Windows
  cross-compiles). macOS is built on an ephemeral GitHub Actions `macos-*`
  runner.
* **ADR 0003 is amended, not withdrawn.** Its purpose -- nothing installed on
  the developer's machine -- is preserved exactly. What is permitted is a build
  on an **ephemeral, publicly auditable CI runner** whose definition is a file
  in this repository. The owner's own Mac remains out of bounds, which is the
  point of option B's rejection: a private build host is both an ADR 0003
  violation and a reproducibility regression, because nobody but the owner could
  ever re-run it.
* **CI is built from nothing.** A `.github/workflows/` pipeline is new work, not
  an increment.
* **The reproducibility claim is stated at the strength it actually has.** Until
  two independent builders produce matching hashes for a platform, the project
  claims only what it can show: pinned inputs, a published hash per artefact,
  and a documented build anyone can repeat. Where a platform's build is
  bit-for-bit reproducible, it is claimed for that platform and no other. This
  follows the standing rule that without an external audit no strong guarantee
  is claimed.

### What native packaging costs beyond compiling

This is recorded because it is where the heaviest-weighted criteria are actually
at stake, and because the container was providing all three of these for free.
Compiling three binaries is the small part.

* **Auto-start and restart survival -- three implementations.** A systemd unit
  on Linux, a Windows service, and a launchd agent on macOS. This is not polish:
  the product is a dead man's switch, and a switch that does not come back after
  a power cut is not a switch. `docker compose` with a restart policy gave this
  in one line, on all three systems, for free.
* **HTTPS without a reverse proxy.** The container path could assume a proxy in
  front. A downloaded binary cannot assume anything, so the server has to
  terminate TLS itself or the install guide has to teach a non-technical person
  to put something in front of it. **This ties directly to Q-028 (how the
  instance gets a public HTTPS address), which is still unanswered**, and it is
  the reason no implementation task is created by this ADR.
* **An installer per platform.** A non-technical person does not untar an
  archive and move a binary onto their `PATH`. Each platform needs an installer,
  and macOS and Windows installers that are not signed produce an alarming
  warning on first run -- signing needs paid certificates, which is its own
  decision nobody has taken.

**This is substantial work, and February's list was already full before this
decision.** It is not additive capacity: something would have to come out. No
figure is put on it -- an invented estimate presented beside verified facts
reads as data and is not.

### What should come out is the owner's call, not this ADR's

The planner suggested to the owner on 2026-11-03 that the **duress-PIN block
(T-065 to T-068)** is the candidate to cut, on the grounds that no
jury reaches a duress feature if the installation fails first. **That is a
suggestion, not a decision.** The duress design is the owner's own, taken on
2026-10-26 (Q-031) and written into ADR 0023 and ADR 0024, and withdrawing it
removes a privacy property from the entry's heaviest-weighted criterion. The
choice of what to cut belongs to the owner and is recorded as open (Q-039).

### Consequences

* Good, because the entry now answers rule 2 the way the body that judges it
  said it prefers, instead of defending a reading of it.
* Good, because "download and run" is a materially better answer to rule 3 and
  to the ease-of-use criterion than "install Docker Desktop, then use a
  terminal" -- which ADR 0022 already recorded as an accepted cost rather than a
  solved problem.
* Good, because the project finally gets CI, which every task's `make check` has
  so far been run by hand or by an agent.
* Good, because the macOS build is defined by a file in a public repository and
  runs on a runner anyone can read the definition of, so it is more verifiable
  than any machine the owner owns.
* **Bad, because it costs work February does not have room for**, so something
  already planned would not be built. That is the decision's real price.
* **Bad, because it weakens the reproducibility claim before it strengthens
  it.** One container image with pinned inputs was a tidy criterion-5 story.
  Three artefacts across three toolchains, one of them on a host the project
  does not pin, is three stories, and the macOS one cannot currently promise
  bit-for-bit equality to a third party's build.
* Bad, because GitHub Actions becomes a dependency of the release process, and
  the macOS runner's image is controlled by GitHub and changes without notice.
* Bad, because unsigned binaries on macOS and Windows will warn the user on
  first run, which partly eats the ease-of-use gain this decision is for. No
  decision has been taken on paid signing certificates.
* Bad, because auto-start now has three implementations to keep working on three
  systems, each of which can break independently and none of which the test
  suite can exercise in a Linux container.
* Neutral, because the container path is not withdrawn: ADR 0022's three-command
  `make` install stays supported and keeps working for owners who prefer it.

### Confirmation

Not yet enforceable by command, and this ADR deliberately does not pretend
otherwise: nothing here is implemented, and the implementation tasks are not
created (see below). What a later task must make checkable:

* A published artefact per platform, each with its SHA-256, produced by a
  workflow file in this repository.
* A command that rebuilds a platform's artefact and compares its hash to the
  published one, per platform, rather than one target standing for all three.
* The documentation states, per platform, which reproducibility property holds
  -- pinned-and-repeatable, or bit-for-bit -- and never claims the stronger one
  where only the weaker one has been shown.
* An instance started from a native install survives a reboot of its host, for
  each of the three service managers.

### Why no implementation tasks yet

**Settled on 2026-11-07: none will be created.** The ADR is `rejected` and
native packaging is deferred, so nothing below is pending work. Q-038 was
closed as rejected and Q-039 as moot -- nothing comes out of February, because
the native packaging work does not enter it. Q-028 was closed on the same day
for an unrelated reason (reachability is the owner's own deployment problem),
so it gates nothing here either. The paragraph is kept as written because it
records what a revival in January would have to settle first.

As written on 2026-11-03, this ADR was `proposed` and two things had to land
before the packaging work could be planned:

1. **The owner accepts this ADR** (Q-038), including the amendments to 0003,
   0019 and 0022 and the cost in February's budget.
2. **Q-028 is answered.** How the instance gets a public HTTPS address decides
   whether the server terminates TLS itself, which decides what the installer
   installs and what the service unit runs. Planning the packaging before that
   answer would be planning it twice.

The owner's choice of what February loses (Q-039) is not a hard blocker on
planning, but it is on starting.

## Pros and Cons of the Options

### A. macOS binary on a GitHub Actions macOS runner

* Good, because the build host is ephemeral and its definition is public, so a
  third party can read exactly how the artefact was produced and re-run it.
* Good, because the developer's machine stays clean, which is ADR 0003's actual
  purpose.
* Good, because the same pipeline produces Linux and Windows, so one mechanism
  covers all three.
* Bad, because the project has no CI at all today, so this is a pipeline from
  zero.
* Bad, because the runner image is GitHub's, pinned only as far as GitHub pins
  it, which is the weak link in the reproducibility claim.

### B. macOS binary on the owner's own Mac

* Good, because it needs no CI and could be done this week.
* Bad, because it installs a toolchain on the developer's machine, which
  **breaks ADR 0003's purpose**, not merely its wording.
* Bad, because a build nobody but the owner can run is the opposite of what
  criterion 5 asks for. The artefact would have to be trusted rather than
  verified.
* Rejected by the owner on 2026-11-03.

### C. macOS through Docker only, native binaries for Linux and Windows

* Good, because it is the cheapest, and recovers two of the three platforms
  natively -- which is precisely what ADR 0019's 2026-10-19 note said was
  recoverable.
* Bad, because it leaves the one platform where Docker Desktop's licence and
  friction are worst still requiring Docker, after the organisers said they
  prefer it not be necessary. It answers the question with "two out of three".
* Rejected by the owner on 2026-11-03.

## More Information

Q-021 is closed by this ADR: the question "accept the Docker-only risk, or plan
native binaries?" was answered by the organisers, and the answer was neither
"accept" nor a free choice -- it was a stated preference, which this ADR follows.

The owner's recorded decision of 2026-10-19 inside ADR 0019 ("the container is
the entry's answer to rule 2, and the organisers will not be asked how they read
it") is superseded by this one. It is left in place in that file, with a pointer
here, because the decision record shows what was decided and why it changed, not
only the latest state.

Related: ADR 0003, ADR 0019, ADR 0022, ADR 0023 (the duress block named as a cut
candidate), ADR 0024.

**Question states after this ADR's rejection on 2026-11-07:** Q-021 is closed,
but **not by this ADR any more** -- its substance returns to ADR 0019 and
ADR 0022, which are once again the operative answer to rule 2, now carrying the
organisers' preference as an accepted unmet risk. Q-038 is closed as
**rejected**. Q-039 is closed as **moot**. Q-028 is closed on its own terms
(the owner deploys as their technical skill allows; the project supports and
documents no specific HTTPS path) and no longer blocks anything here.

The duress block (T-065 to T-068) named above as a cut candidate is **not**
cut: with native packaging deferred there is nothing to pay for.
