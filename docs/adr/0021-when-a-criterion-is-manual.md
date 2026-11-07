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
| Whether a non-technical person understands a screen or a wording | manual |
| Whether a document says, or omits, anything at all | manual |

**The third row of this table originally read "whether a forbidden claim is
absent, or a required caveat present, in a doc comment | automated", and it is
withdrawn by the amendment of 2026-11-07 below.** Presence in prose is no
longer automated either. What remains automated is a claim *about the code*,
proved by executing the code — never by reading the sentence that states it.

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

T-048 converted the three criteria this ADR was written against — the entropy
claims in the engine, the VSS claim boundary of ADR 0012, and the
`material_digest` caveat — into executing checks. **Of those three, only the
entropy claim remains a model under the amendment of 2026-11-07**, because it
computes the property; the two that work by inspecting the words of a comment
are the shape the amendment forbids, and T-048 is `done` so they are left as
they were verified at the time. The six usability criteria
(T-028, T-029, T-034, T-035, T-036, T-037) stay manual under this rule and are
the reference example of what manual is for.

## Amendment, 2026-11-07: no criterion asserts over documentation prose

The owner gave a standing rule on 2026-11-07, wider than any one task:

> *"me molesta en general que haya tests testeando la documentacion. Eso ya lo
> revisaremos a fondo en un pase final antes de entregar. La documentacion esta
> viva durante el desarrollo, actualizala siempre."*

**No DoD criterion may assert over documentation prose.** Not a grep, not a
test that opens a `.md` file or a doc comment and inspects its words, not a
pinned literal sentence. This covers the project's own documents, the README,
the ADRs, the install guide and rustdoc prose alike.

The reason is not that such checks are hard to write well. It is that **a test
over prose can only show that certain words appear, never that what they say is
true.** This project already paid for exactly that: a comment claimed 160 bits
of entropy while the code produced 100, and a verifier read the line, said it
had derived the figure, and passed it. A check pinning that sentence as a
literal would have passed too, and would have been just as wrong — it would
have certified the false claim as present rather than as true.

What does **not** change:

* **The documentation obligation stays.** Documentation is live during
  development and is updated continuously as part of the work that changes what
  it describes. It belongs in a task's `scope.in`; it does not belong in its
  `dod`.
* **A person reading prose stays.** This rule removes *tests* that read prose,
  not *readers*. Where a document must be judged, the judgement is manual and
  the owner's (ADR 0014). T-036's criterion asking the owner to follow
  `docs/install.md` on a clean machine is the reference example of what this
  ADR calls a manual criterion, and it is untouched.
* **Claims about the code are still automated**, by executing the code. The
  160-bit defect is caught by computing the entropy, not by reading the comment
  about it.

One thorough human documentation pass happens before submission, ahead of
10 Feb 2027. Until then nothing verifies the prose by command.

### Reconciling the earlier prose lesson

`docs/tasks/README.md` and the parent `CLAUDE.md` carried a lesson that where
an artefact is prose, the exact sentences should be pinned as literals so any
change fails and a human decides. That lesson was reached honestly — three
rounds of T-048 showed that no command can decide whether a negation governs a
claim in ordinary English. **It is now narrower than the owner wants.** The
owner does not want a better test over prose; they want no test. The lesson is
amended to say that prose is not verified by command at all, and that where a
document must be judged, the judgement is manual and the owner's. What survives
of it is its finding, which is this ADR's own reason: a command cannot decide
what a sentence means.

**Standing rule given by the owner on 2026-11-07. Recorded as Q-040.**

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
