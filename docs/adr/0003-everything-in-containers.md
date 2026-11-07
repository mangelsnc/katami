---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# All development in containers

## Context and Problem Statement

The toolchain must not be installed on the developer's machine. On top of that,
contest criterion 5 requires verifiable binaries and a reproducible build,
which needs a deterministic build environment.

## Decision Drivers

* User requirement: nothing installed locally
* Criterion 5: reproducible build, verifiable by a third party
* Docker is available on the development machine

## Considered Options

* Containers with a pinned toolchain
* Local installation with `rustup` and a fixed version
* Nix

## Decision Outcome

Chosen option: **containers with a pinned toolchain** in
`rust-toolchain.toml` and `docker/Dockerfile.dev`.

This is not just convenience: a containerised, deterministic build environment
**is** the evidence criterion 5 asks for. A third party can reproduce the build
without trusting anybody's machine.

### Consequences

* Good, because the developer's machine stays clean.
* Good, because the build is identical locally and in CI, and verifiable by
  anyone.
* Bad, because every `cargo` invocation starts a container: there is latency.
  Mitigated with persistent volumes for the registry and the `target`
  directory.
* Bad, because the final build for macOS and Windows cannot be done entirely
  inside Linux containers (signing, system webview). Unresolved. The route
  proposed on 2026-11-03 -- a macOS binary on an ephemeral GitHub Actions
  runner -- was
  [ADR 0025](0025-native-binaries-as-the-primary-distribution.md), which the
  owner **rejected on 2026-11-07**, deferring native packaging. It stays
  unresolved, and this ADR's rule is unamended: nothing is built outside a
  container.

### Withdrawn amendment, 2026-11-03 to 2026-11-07: the CI-runner exception

An amendment permitting a build on an **ephemeral CI runner whose definition is
a file in this repository and whose logs are public** was added here on
2026-11-03, as a consequence of
[ADR 0025](0025-native-binaries-as-the-primary-distribution.md) making native
binaries the primary distribution path.

**The owner rejected ADR 0025 on 2026-11-07 and the amendment is withdrawn with
it.** This ADR stands exactly as it did before: everything is built in
containers and nothing is installed on the developer's machine. There is no
CI-runner exception, because there is no macOS build to make one for -- Docker
remains the working and the shipping path.

The note is kept rather than deleted so that a reader who finds the amendment
referenced elsewhere can see that it was withdrawn and why. If native packaging
is re-opened in January 2027, this exception is one of the things that has to
be decided again.

### Confirmation

`make test` and `make lint` require nothing installed beyond Docker.
Changing the channel in `rust-toolchain.toml` changes the binaries, so the
version is part of the reproducibility contract.

## More Information

Nix would give stronger reproducibility, but it adds a learning curve of its
own that does not fit the hour budget. Worth reconsidering if reproducibility
with Docker turns out to be insufficient.
