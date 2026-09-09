---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# English as the project language

## Context and Problem Statement

The project started in Spanish: code comments, tests, ADRs, agent definitions
and the task harness. It is a submission to #cryptograFREE, an *international*
contest, and the rules require permanent public open source with a permanent
mirror. Whoever reads or forks this repository will most likely not read
Spanish.

## Decision Drivers

* Contest rule 1: permanent, irrevocable public open source
* Contest rule 3: user documentation, aimed at non-technical people
* Criterion 5: documentation quality and binary verifiability
* A tool meant to outlive its author needs contributors beyond one language

## Considered Options

* English everywhere
* English in code, Spanish in documentation
* Spanish only in user-facing documentation, English in everything else

## Decision Outcome

Chosen option: **English everywhere** — code, comments, test names, commit
messages, ADRs, agent definitions, task files and the harness.

Test names are included: a test name is a sentence describing a property, and
it is the first thing a reader sees when a test fails.

### Consequences

* Good, because anyone can read the repository without translating it.
* Good, because it removes the mixed-language state that makes a codebase feel
  unmaintained.
* Bad, because existing task logs stay in Spanish. They are append-only
  (see `docs/tasks/SCHEMA.md`), so they are **not rewritten**: history stays as
  it was written and new entries are in English.
* Bad, because the migration touches ~40 files at once, which makes one large
  commit. Accepted: a partial migration would leave the repo mixed for longer.

### Confirmation

`make check-language` fails if source, tests, docs or the harness contain
Spanish-specific characters or common Spanish words. Task log entries written
before this ADR are excluded, since they cannot be edited.

## More Information

User-facing documentation may be *additionally* translated into Spanish later,
as a separate file — never by replacing the English original.
