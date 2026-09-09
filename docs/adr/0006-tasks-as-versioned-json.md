---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Tasks as versioned JSON in the repository

## Context and Problem Statement

The project runs a harness of three agents (planner, implementer, verifier)
working autonomously. They need a task store where each one can see the state
of every task and tell when it is their turn to act. The choice was left open
between Linear, SQLite and JSON files.

## Decision Drivers

* User requirement: the development process must be **documented**
* Three agents must read and write state without stepping on each other
* The agents work with file and shell tools, not with GUIs
* This is a single-developer project

## Considered Options

* JSON files in the repository, one per task, with the directory as the state
* SQLite
* A board in Linear

## Decision Outcome

Chosen option: **JSON in the repository, one file per task**, with the
directory indicating the state (`docs/tasks/<state>/<id>.json`). Changing state
is a `git mv`.

Main reason: **task history stays in git, next to the code that resolves it**.
A state transition shows up in a diff and in the log. That is literally what
was asked for by requiring the development process to be documented.

### Consequences

* Good, because the history is free and auditable: `git log docs/tasks/` tells
  the story of the project.
* Good, because there is no network or external-service dependency, consistent
  with the offline-first spirit of the product (ADR 0007).
* Good, because an agent can read the complete state with `ls` and `cat`, with
  no client and no credentials.
* Bad, because there are no rich queries or aggregate views. Offset by
  `make board`, which rebuilds the board by reading the files.
* Bad, because keeping state in the directory name allows inconsistent states
  if someone copies instead of moving. Detected by `make validate-tasks`.

### Confirmation

`make board` shows the board. `make validate-tasks` checks that every file
satisfies `docs/tasks/SCHEMA.md` and that no id is duplicated across states.

## Pros and Cons of the Options

### SQLite

* Good, because it allows rich queries and guarantees integrity.
* Bad, because **it is a binary**: state transitions do not show up in a diff
  or in a review. It breaks the requirement to document the development
  process.

### Linear

* Good, because the UI is excellent and an MCP connection already exists.
* Bad, because it moves the truth out of the repository: state lives in a
  third-party service, decoupled from the commit that resolves the task.
* Bad, because it adds a network dependency to a flow that must be able to run
  on its own.

## More Information

If a richer view is ever needed, it can be generated from the JSON files
without changing the store.
