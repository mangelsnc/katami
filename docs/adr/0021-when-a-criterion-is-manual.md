---
status: accepted
date: 2026-10-23
deciders: [mangel]
consulted: []
informed: []
---

# When a criterion is manual

## Context and Problem Statement

ADR 0014 settled **who** closes a `manual` criterion: the owner, and nobody
else. It never said **when** a criterion should be marked manual in the first
place. In practice "a command cannot decide this" has been read as "a person
would have to read it", and claims about the code ended up waiting on a human
reader.

That reading is not merely slow, it is less reliable than a test. The
cryptographic engine speaks only to two frontends over an API; no human reads
its comments in the course of using the product. Asking a person to read a doc
comment and judge whether its arithmetic is right is weaker than computing the
arithmetic.

It has already failed in exactly that way. A doc comment in `secret.rs` claimed
a generated secret carried 160 random bits. The verifier of T-023 examined that
claim, reported that it had derived the figure, and approved it. T-045 later
computed it: the code produced 100 bits. A human reading attentively, under the
rule that a human is the authority, got a number wrong that a short assertion
would have caught.

## Decision Drivers

* A claim about the code is a fact, and facts about code are checkable by
  running the code — judgement adds nothing and can be mistaken
* ADR 0014's cost is real: every manual criterion blocks its task on the
  owner's availability, so manual must be spent where only a person can decide
* Contest criterion 2 is ease of use, judged by people on people; those
  questions genuinely cannot be reduced to a command
* A check must still die when the property breaks — automating a criterion by
  writing a grep that prose satisfies is worse than leaving it manual
* The engine has no human reader, so "a reviewer would notice" is not a control
  that exists here

## Considered Options

* Mark a criterion manual only when a person's understanding, or a document's
  completeness, is what is being judged
* Keep the current practice: manual whenever a command feels awkward to write
* Automate everything and drop manual criteria entirely

## Decision Outcome

Chosen option: **a criterion is manual when what is judged is whether a
*person* understands something, or whether a *document* is missing something. A
claim about the code is proved by the code.**

The test to apply when writing a criterion:

| What is being judged | Kind |
|---|---|
| Whether a figure, invariant or guarantee stated about the code is true | automated |
| Whether the code still has a structure (a call, a separation, a primitive) | automated |
| Whether a forbidden claim is absent, or a required caveat present, in a doc comment | automated |
| Whether a non-technical person understands a screen or a wording | manual |
| Whether a document omits something it should say | manual |

The asymmetry between the last two rows and the third is deliberate. Whether a
required sentence **is present** is a matter of fact and can be asserted.
Whether a document is **complete** — what is missing — cannot be, because the
set of things that ought to be said is not enumerable by a command. Presence is
automated; adequacy stays manual. A criterion that conflates the two should be
split.

This does not weaken ADR 0014. Criteria that remain manual are still the
owner's alone, and still block their task in `review`. What changes is that
fewer criteria qualify, so the owner's attention is spent on the questions only
a person can answer.

### Consequences

* Good, because claims about the engine are verified by execution rather than
  by a reader's confidence, which is the failure that already occurred.
* Good, because the owner's queue shortens, and what remains in it genuinely
  needs them.
* Good, because an automated claim check keeps working on claims added later,
  while a human review only ever covered what existed on the day it was read.
* Bad, because a check over doc comments is harder to write than one over
  behaviour, and a careless one is satisfied by the prose it inspects. The
  guard against that is the existing `code_only` discipline in the store tests
  and `make validate-tasks`'s rejection of prose-satisfiable greps.
* Bad, because the boundary between "missing" and "absent" takes judgement to
  apply. The table above is the tiebreaker; when it is still unclear, prefer
  manual and say why in the criterion.

### Confirmation

T-048 converts the three criteria this ADR was written against — the entropy
claims in the engine, the VSS claim boundary of ADR 0012, and the
`material_digest` caveat — into executing checks. The six usability criteria
(T-028, T-029, T-034, T-035, T-036, T-037) stay manual under this rule and are
the reference example of what manual is for.

## Pros and Cons of the Options

### Manual whenever a command feels awkward to write

* Good, because it needs no rule and never argues about a boundary.
* Bad, because awkwardness is a property of the person writing the criterion,
  not of the claim, so the same claim is manual or not depending on who wrote
  it.
* Bad, because it produced the 160-bit error: the claim was checkable, and was
  sent to a human instead.

### Automate everything and drop manual criteria

* Good, because nothing ever blocks on availability.
* Bad, because it forces a fake command for questions about people, which is
  the prose-satisfiable grep this project has already been bitten by.
* Bad, because it contradicts ADR 0014 and contest criterion 2: whether a
  non-technical person can use the product is not decidable by a test.

## More Information

* ADR 0014 — who closes a manual criterion. This ADR narrows which criteria
  qualify; it does not change the authority.
* ADR 0011 — code and tests are the documentation. A claim in a comment is part
  of the documentation, so it is held to the same standard as a test.
* ADR 0012 — the claim boundary whose enforcement T-048 automates.
* ADR 0020 — mutation testing of the engine: the same reasoning, that a check
  which cannot fail proves nothing.

**Accepted by the owner on 2026-11-03** (Q-026), as written.
