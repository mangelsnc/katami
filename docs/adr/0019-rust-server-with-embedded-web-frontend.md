---
status: accepted
date: 2026-10-18
deciders: [mangel]
consulted: []
informed: []
---

# A Rust server with an embedded web frontend, shipped as a reproducible container image

Supersedes [ADR 0002](0002-tauri-rust.md) once accepted.

## Context and Problem Statement

ADR 0002 chose Tauri to ship a desktop client on Windows, macOS and Linux. The
owner has decided there is no desktop application: Eternia is a web application
each owner hosts (ADR 0018). Tauri has nothing left to do, but the reasons
ADR 0002 gave for Rust still apply, and contest rule 2 still asks for the same
thing: Windows, macOS and Linux, verifiable binaries, and a documented
reproducible build. This ADR decides what the server is written in, what the
artefact is, and how rule 2 and rule 3 are met by a self-hosted web
application.

## Decision Drivers

* Rule 2: runs on all three operating systems, binaries a third party can
  verify, a reproducible build that is documented
* Rule 3: installation a non-technical person can follow
* ADR 0003: everything builds in a container; nothing is installed on the host
* ADR 0004 and ADR 0009: the cryptography already exists as a tested Rust
  library (`crates/core`), checked against official vectors
* ADR 0017: the browser interface is Vue + TypeScript + Vite
* ~200 h budget: one language on the server, one artefact to verify

## Considered Options

* **A. One Rust binary** that serves the HTTP API and the built frontend as
  embedded static files, shipped as a container image
* **B. A Rust API plus a separate frontend server** (for example nginx serving
  the Vite build), shipped as two images
* **C. A Node backend** with the cryptography called from Rust through bindings

## Decision Outcome

Chosen option: **A**.

* **The server** is a Rust crate, `crates/server`, using an established async
  HTTP framework. It is the only crate allowed network dependencies. It depends
  on `crates/core` for every cryptographic operation and adds none of its own
  (ADR 0004).
* **The frontend** (ADR 0017) is built by Vite into static files, which the
  server embeds at compile time and serves from its own origin. One process, one
  port, no second server.
* **The artefact** is one container image, built from a pinned base, with the
  binary as its only payload beyond the base. Running the instance is one
  `docker compose up` with a configuration file and a data directory mounted.

### How rule 2 is met

> **Operative again as of 2026-11-07.** On 2026-11-03 this section was marked
> superseded in part by
> [ADR 0025](0025-native-binaries-as-the-primary-distribution.md), which made
> native binaries the primary distribution path. **The owner rejected ADR 0025
> on 2026-11-07** and deferred native packaging to a possible review in January
> 2027, so this section and the owner's decision of 2026-10-19 below it are the
> project's answer to rule 2 once more, unamended.
>
> **What changed, and is carried here as a known risk rather than resolved:**
> the organisers were asked on 2026-11-03 how they read rule 2 and answered
> that **it is preferable that Docker not be necessary**. The container path
> does not meet that preference. The risk this section's last `Consequences`
> bullet records is therefore no longer hypothetical -- it is confirmed and
> **accepted deliberately**, against an eliminatory rule, because Docker stays
> the working and shipping path to 10 Feb 2027.

* **Cross-platform** by the container: the same image runs on Linux natively
  and on Windows and macOS through Docker Desktop. The browser side is any
  current browser on any system, including the heirs' phones.
* **Verifiable**: the image is published with its digest and the SHA-256 of the
  binary inside it. Anyone can rebuild from the tagged source and compare.
* **Reproducible**: the Rust toolchain is pinned (`rust-toolchain.toml`), Rust
  dependencies are locked (`Cargo.lock`, built with `--locked`), frontend
  dependencies are locked (`package-lock.json`, installed with `npm ci`),
  timestamps come from `SOURCE_DATE_EPOCH`, and build paths are remapped. A
  `make verify-repro` target builds twice from clean state and fails if the two
  binaries differ.

**Native binaries are not part of this decision.** (Withdrawn on 2026-11-03 by
ADR 0025 and **restored on 2026-11-07** when the owner rejected it. The
technical account below never stopped being accurate; it is what a revival of
native packaging would have to solve.) A Linux binary is the image's
payload and comes for free. A Windows binary can likely be cross-compiled in the
container. A macOS binary cannot be built in a Linux container without Apple's
SDK, whose licence does not permit that, so it would need a macOS build host,
which ADR 0003 does not allow. If native binaries become necessary, that is a
new decision.

> **Owner's decision (2026-10-19) -- stands.** It was marked superseded on
> 2026-11-03 by ADR 0025 and is **operative again from 2026-11-07**, when the
> owner rejected that ADR.
>
> One half of it did not survive and is corrected here: the organisers **were**
> asked, on 2026-11-03, and answered that Docker should preferably not be
> necessary. The other half -- accepting the risk rather than resolving it --
> is what the owner re-affirmed on 2026-11-07, now knowing the answer.
>
> The container is the entry's answer to
> rule 2, and the organisers will not be asked how they read it. The risk is
> accepted as stated below rather than resolved.
>
> Two things follow, and they are the reason this is a decision rather than an
> omission. First, the entry must say in its own documentation that Windows and
> macOS run the image under Docker Desktop, so a jury reads it from us rather
> than discovering it. Second, the door is narrower than the paragraph above
> suggests: only **macOS** is actually blocked, by a build host ADR 0003
> forbids. Linux is the payload and Windows cross-compiles. If the risk turns
> out to bite, two of the three platforms are recoverable without revisiting
> this architecture — which is worth knowing before anyone concludes the web
> direction closed the door.

### How rule 3 is approached

Not solved by this ADR, and it should not pretend otherwise. One command and
one configuration file is as simple as self-hosting gets, but it still assumes
Docker, a machine that is always on, and a public HTTPS address (ADR 0018).
What this ADR commits to is that the image needs nothing else: no external
database, no second service, configuration in one file. Hosting guidance for a
non-technical owner is documentation work, tracked as a task.

### Consequences

* Good, because the cryptography that already passes official vectors is used
  unchanged, in the same language, with no binding layer to get wrong.
* Good, because one binary in one image is one thing to verify, which keeps
  criterion 5 credible.
* Good, because the frontend and the API share an origin, so the content
  security policy can be `'self'` and cookies can be `SameSite=Strict`.
* Bad, because a second toolchain (Node) enters the dev image and a second
  lockfile has to stay reproducible.
* Bad, because "runs on Windows and macOS" means "runs under Docker Desktop".
  A jury may read rule 2 as asking for native binaries. That risk is stated
  here rather than discovered at judging. **It materialised**: the organisers
  answered on 2026-11-03 that Docker preferably should not be necessary. The
  response proposed, ADR 0025, was **rejected by the owner on 2026-11-07**, who
  deferred native packaging to a possible review in January 2027. The risk is
  therefore **accepted knowingly and left unmet** against an eliminatory rule,
  which is a stronger statement than the one originally written here.
* Bad, because embedding the frontend means every frontend change rebuilds the
  binary. Development uses Vite's dev server against the API to avoid that.

### Confirmation

* `make check-no-network` passes: no crate but `crates/server` has an HTTP or
  network dependency.
* `make verify-repro` exists and passes: two clean builds produce the same
  binary hash.
* The server's responses carry a content security policy with no remote origin,
  checked by a test that reads the header from a running router.

## Pros and Cons of the Options

### B. Rust API plus separate frontend server

* Good, because frontend changes do not rebuild the Rust binary.
* Bad, because two images, two processes and a cross-origin setup, each one more
  thing for a non-technical owner to get wrong.

### C. Node backend with Rust bindings

* Good, because one language across frontend and backend.
* Bad, because the security boundary would cross a binding layer, and the
  server's own logic (sessions, the switch, unlock) would sit outside the
  tested Rust code.

## More Information

### Component layout, settled 2026-10-24

The owner had pictured a monorepo of four components — engine, vault, DMS and
heirs' portal — each in its own directory. The tree grew by technical layer
instead: `crates/core` and `crates/store` are the engine, and `crates/server`
holds everything else. Offered the choice of splitting the server into a crate
per component now, while it is still four files, the owner chose to leave it as
it is.

What that costs, recorded so it is a decision and not an accident: the
boundaries between vault, switch and heirs' portal are a matter of discipline
inside one crate rather than something `cargo` refuses to compile. The engine's
own boundary is unaffected — it is a separate crate and `make check-no-network`
still enforces it.



Related: ADR 0002, ADR 0003, ADR 0004, ADR 0009, ADR 0017, ADR 0018.
