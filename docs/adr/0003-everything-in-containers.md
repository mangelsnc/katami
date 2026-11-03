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
  inside Linux containers (signing, system webview). Settled by
  [ADR 0025](0025-native-binaries-as-the-primary-distribution.md): a macOS
  binary is built on an ephemeral GitHub Actions runner.

### Amendment, 2026-11-03: an ephemeral public CI runner is permitted

[ADR 0025](0025-native-binaries-as-the-primary-distribution.md) makes native
binaries the primary distribution path, and a macOS binary cannot be built in a
Linux container: Apple's SDK licence does not permit it. This ADR as written
left no room for that, so it is amended rather than worked around.

**What is permitted:** a build on an **ephemeral CI runner whose definition is
a file in this repository and whose logs are public** -- today a GitHub Actions
`macos-*` runner. The runner is created for the build and destroyed after it.

**What is still forbidden, and is this ADR's actual purpose:** installing a
toolchain on the developer's own machine. The owner's Mac is not a permitted
build host. The distinction is not a technicality -- a private build host also
destroys criterion 5's property, since nobody but its owner could repeat the
build, which is exactly why ADR 0025 rejected that option.

Linux and Windows are unaffected: both are built in the pinned container this
ADR already defines.

**What the amendment costs:** the macOS runner's image, SDK and linker are
pinned only as far as GitHub pins them, so for that platform the build
environment is not under this project's control. ADR 0025 records that the
reproducibility claim is therefore stated per platform at the strength actually
shown.

### Confirmation

`make test` and `make lint` require nothing installed beyond Docker.
Changing the channel in `rust-toolchain.toml` changes the binaries, so the
version is part of the reproducibility contract.

## More Information

Nix would give stronger reproducibility, but it adds a learning curve of its
own that does not fit the hour budget. Worth reconsidering if reproducibility
with Docker turns out to be insufficient.
