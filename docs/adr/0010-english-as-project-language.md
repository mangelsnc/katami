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

## Amendment, 2026-11-07: a verbatim quotation of someone's words is exempt

A decision record that paraphrases what the owner said is worth less than one
that quotes them, and the owner speaks Spanish. On 2026-11-07, asked whether
such quotations were an exception to this ADR or a defect in the check, the
owner chose to teach the check: *"Permitir citas textuales."*

**Scope of the exception.** Inside a Markdown blockquote, the span between the
double quotes of a quotation is exempt from this ADR. Everything else stays
obliged to be English — including **unquoted** Spanish prose inside a
blockquote, and quoted Spanish outside one. The exemption is deliberately not
"a blockquote line": a whole document indented as a blockquote would then be
invisible to the check, which would turn an exception into a hole.

The quotation may wrap over several lines, because real quotations do. It may
not escape its blockquote: an unterminated quote stops exempting at the end of
the blockquote rather than silencing the rest of the file.

This is the same shape as the Spanish user documentation already listed in
`scripts/check_language.py`: narrow, written down, and recorded here rather
than left as a line of code nobody can trace to a decision.

### Confirmation of the amendment

`scripts/check_language.py` implements it in `strip_quoted_speech`. The rule
was checked on the day it was written by planting Spanish in each shape it must
still reject — ordinary prose, a blockquote with no quotation marks, a whole
paragraph blockquoted, a quotation outside a blockquote, and prose following a
closed quotation on the same blockquote line — and confirming the check failed
on every one of them, and passed only on the real case.
