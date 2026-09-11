# Architecture decisions

[MADR](https://adr.github.io/madr/) format. One file per decision:
`NNNN-title-in-kebab-case.md`. Numbers are never reused.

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
| [0002](0002-tauri-rust.md) | Tauri + Rust as the client stack | accepted |
| [0003](0003-everything-in-containers.md) | All development in containers | accepted |
| [0004](0004-audited-primitives-only.md) | Never write our own cryptography | accepted |
| [0005](0005-two-activation-mechanisms.md) | Two recovery activation mechanisms | accepted |
| [0006](0006-tasks-as-versioned-json.md) | Tasks as versioned JSON in the repository | accepted |
| [0007](0007-offline-core-no-trusted-operator.md) | Offline-capable core, no trusted operator | accepted |
| [0008](0008-self-hosted-companion.md) | Optional self-hosted companion | accepted |
| [0009](0009-vsss-rs-for-threshold-sharing.md) | vsss-rs for threshold sharing | accepted |
| [0010](0010-english-as-project-language.md) | English as the project language | accepted |
| [0011](0011-code-as-documentation.md) | Code and tests are the documentation | accepted |
| [0012](0012-share-integrity-without-vss.md) | Share integrity by commitment, not VSS | accepted |
| [0013](0013-parallel-agents-need-isolation.md) | Parallel agents need an isolated tree | accepted |
| [0014](0014-manual-criteria-belong-to-the-human.md) | Manual criteria belong to the human | accepted |
