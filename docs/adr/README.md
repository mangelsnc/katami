# Architecture decisions

[MADR](https://adr.github.io/madr/) format. One file per decision:
`NNNN-title-in-kebab-case.md`. Numbers are never reused.

The project was called Eternia until 2026-12-28: records written before then
keep that name.

## Before deciding anything

**Read the index below.** If your decision clashes with an `accepted` ADR, do
not take it: either follow what was agreed, or propose a new ADR that
supersedes the previous one, explaining what changed. Reopening a settled
decision without leaving a trace is the fastest way to make a project
contradict itself.

Statuses: `proposed` · `accepted` · `rejected` · `deprecated` · `superseded by NNNN`

## Index

| # | Decision | Status |
|---|---|---|
| [0001](0001-mit-license.md) | MIT license for the whole project | accepted |
| [0002](0002-tauri-rust.md) | Tauri + Rust as the client stack | superseded by 0019 |
| [0003](0003-everything-in-containers.md) | All development in containers | accepted |
| [0004](0004-audited-primitives-only.md) | Never write our own cryptography | accepted |
| [0005](0005-two-activation-mechanisms.md) | Two recovery activation mechanisms | superseded by 0016 |
| [0006](0006-tasks-as-versioned-json.md) | Tasks as versioned JSON in the repository | accepted |
| [0007](0007-offline-core-no-trusted-operator.md) | Offline-capable core, no trusted operator | superseded by 0018 |
| [0008](0008-self-hosted-companion.md) | Optional self-hosted companion | superseded by 0018 |
| [0009](0009-vsss-rs-for-threshold-sharing.md) | vsss-rs for threshold sharing | accepted |
| [0010](0010-english-as-project-language.md) | English as the project language | accepted |
| [0011](0011-code-as-documentation.md) | Code and tests are the documentation | accepted |
| [0012](0012-share-integrity-without-vss.md) | Share integrity by commitment, not VSS | accepted |
| [0013](0013-parallel-agents-need-isolation.md) | Parallel agents need an isolated tree (amended 2026-11-03: a worktree does not isolate the build cache) | accepted |
| [0014](0014-manual-criteria-belong-to-the-human.md) | Manual criteria belong to the human | accepted |
| [0015](0015-vault-model-and-what-heirs-hold.md) | Vault model: what the instance stores, what the owner keeps, what heirs hold | accepted |
| [0016](0016-check-in-pipeline-for-the-dead-mans-switch.md) | Check-in pipeline for the dead man's switch (supersedes 0005) | superseded by 0023 |
| [0017](0017-frontend-stack-for-the-web-application.md) | Frontend stack for the web application, in English and Spanish | accepted |
| [0018](0018-self-hosted-web-application.md) | A self-hosted web application, operated only by its owner (supersedes 0007, 0008) | accepted |
| [0019](0019-rust-server-with-embedded-web-frontend.md) | A Rust server with an embedded web frontend, shipped as a reproducible container image (supersedes 0002) | accepted |
| [0020](0020-mutation-testing-for-the-engine.md) | Mutation testing is required of the cryptographic engine, on its own cadence | accepted |
| [0021](0021-when-a-criterion-is-manual.md) | When a criterion is manual: people and omissions, not claims about the code | accepted |
| [0022](0022-docker-as-the-install-path.md) | Docker is the install path, and the owner is technical by self-selection (answers Q-020, amends 0019) | accepted |
| [0023](0023-final-grace-period-and-channel-diversity.md) | A final grace period, two distinct channel types, late cancellation, and a duress signal (supersedes 0016; clause 7.3 corrected by 0024; clause 5 corrected by 0027) | accepted |
| [0024](0024-comparable-secrets-are-hashed.md) | Nothing comparable is stored in clear, and the owner sets it from the interface (corrects 0023 clause 7.3, amends 0015) | accepted |
| [0025](0025-native-binaries-as-the-primary-distribution.md) | Native binaries as the primary distribution path (rejected 2026-11-07; native packaging deferred, may be revisited in January 2027; its amendments to 0003, 0019 and 0022 are withdrawn) | rejected |
| [0026](0026-design-artifacts-are-the-visual-authority.md) | The owner's design artifacts are the visual authority, and the design system's tokens are the only source of styling (amended 2026-11-07: `docs/design/pins.json` alone holds the pins, not cross-checked against the ADR; amended 2026-11-08: the Mono font comes from `atkinson-hyperlegible-next-mono`) | accepted |
| [0027](0027-an-opened-vault-does-not-stay-open.md) | An opened vault does not stay open: every unlock needs the heirs' keys, and the instance keeps no record of one (corrects 0023 clause 5) | accepted |
