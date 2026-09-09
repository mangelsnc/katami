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
  inside Linux containers (signing, system webview). Unresolved; probably CI
  with native runners via GitHub Actions.

### Confirmation

`make test` and `make lint` require nothing installed beyond Docker.
Changing the channel in `rust-toolchain.toml` changes the binaries, so the
version is part of the reproducibility contract.

## More Information

Nix would give stronger reproducibility, but it adds a learning curve of its
own that does not fit the hour budget. Worth reconsidering if reproducibility
with Docker turns out to be insufficient.
