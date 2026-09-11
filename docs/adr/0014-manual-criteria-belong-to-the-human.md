---
status: accepted
date: 2026-09-11
deciders: [mangel]
---

# Manual criteria belong to the human

## Context and Problem Statement

A DoD criterion marked `manual` exists because no command can decide it: whether
a document is honest, whether a substitute really reaches the same outcome,
whether wording overstates. Until now the verifier agent judged those itself and
closed the task. That makes the agent the final authority on exactly the
questions that were labelled as needing a person.

It has already gone wrong. In T-004 a manual claim-boundary criterion passed
while the README stated the opposite of what shipped, and the error surfaced
only because a later verification looked again.

## Decision Drivers

* A criterion is `manual` precisely because judgement cannot be delegated to a
  command — delegating it to an agent instead misses the point
* The owner is accountable for what this project claims, especially to a contest
  jury: contest rule 3 and criterion 2 are about people, not tests
* An agent reporting "I judged this and it is fine" is unfalsifiable from the
  outside
* Work must not stall silently while waiting on a person who does not know they
  are being waited on

## Considered Options

* The human decides every `manual` criterion, and the task stays open until they do
* The agent judges and the human may override afterwards
* The agent judges, and only flags cases it considers uncertain

## Decision Outcome

Chosen option: **the human decides every `manual` criterion.** An agent may
gather evidence and recommend, but may not close one.

A task with outstanding manual criteria **cannot reach `done`**. It waits in
`review`, and the orchestrator must say plainly that the loop is blocked on the
owner and what they need to check.

Every handover ends with a **manual verification table**: one row per criterion,
stating what to check, the exact command or the text to read, and what to
expect. Where the check is reading a passage, the table names the file and the
section rather than asking the reader to find it.

### Consequences

* Good, because the person accountable for the claims is the one who approves
  them.
* Good, because an agent's judgement becomes evidence to weigh rather than a
  verdict.
* Good, because "what do I actually have to look at" is answered concretely
  instead of left as "review the ADR".
* Bad, because throughput now depends on the owner's availability, and tasks
  will sit in `review` longer. That is the intended cost.
* Bad, because it is tempting to write criteria as automated to avoid the wait.
  Writing a grep that fakes a judgement is worse than waiting, and
  `make validate-tasks` already rejects the prose-satisfiable kind.
* Bad, because the human may approve without looking. Nothing prevents that; the
  table exists to make looking cheap enough that there is no excuse.

### Confirmation

`make validate-tasks` fails if a task in `done` still has an unresolved manual
criterion. The orchestrator states the blocked status in its handover, and the
table is part of that handover rather than a document to hunt for.

## Pros and Cons of the Options

### The agent judges, the human may override

* Good, because nothing ever waits.
* Bad, because an override requires noticing, and the whole reason the criterion
  is manual is that the answer is not obvious.

### The agent judges and flags only what it finds uncertain

* Good, because it reserves attention for hard cases.
* Bad, because confident and wrong is the failure mode that already happened
  here — twice a document asserted a technical property that turned out false.
