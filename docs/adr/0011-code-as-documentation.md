---
status: accepted
date: 2026-09-09
deciders: [mangel]
---

# Code and tests are the documentation

## Context and Problem Statement

The codebase carries a high density of explanatory comments, including comments
restating what the next line does. Comments that duplicate the code rot: the
code changes, the comment stays, and the reader ends up trusting a description
that is no longer true.

## Decision Drivers

* Criterion 3: code quality
* A comment that repeats the code is a second source of truth that nobody
  verifies
* Cryptographic code hides *reasons*, not mechanics: why these parameters, why
  this order, why this rejection

## Considered Options

* Only essential comments; code and tests carry the meaning
* Keep the current comment density
* No comments at all

## Decision Outcome

Chosen option: **only essential comments**.

A comment earns its place when it says something the code cannot:

* **Why**, not what. A parameter choice, a rejected alternative, a constraint
  that comes from outside the file.
* A **non-obvious risk**: reusing a nonce, an error kept deliberately opaque.
* A pointer to an **external source**: an RFC, an ADR, a test vector.

Nothing else. No comments that narrate the next line, no banner separators
naming what the following function already names, no headers that restate the
module name.

**Tests are the specification.** A test name states a property; the test body
shows how that property is exercised. If a behaviour needs prose to be
understood, the first attempt should be a clearer test, not a longer comment.

### Consequences

* Good, because there is less text that can silently go stale.
* Good, because it pushes naming to do the work a comment was covering for.
* Bad, because some context genuinely lives outside the code. That is what
  ADRs are for, and code points to them by number.
* Bad, because "essential" is a judgement call and will be inconsistent at the
  margins. Accepted: the alternative is a rule that produces noise.

### Confirmation

Reviewable in code review, not by a command. The signal to watch: a comment
that would still be true if the line below it changed meaning is a comment
that describes nothing.

## More Information

Rustdoc on public items is documentation, not commentary: it describes the
contract for a caller who will not read the implementation. It stays.
