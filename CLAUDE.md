# Eternia

**Threshold social recovery**: split a secret among people you trust so that no
single one of them can read it, and a large enough group can recover it. The
core works offline, with **no trusted operator** — not even whoever runs it.
Optionally, a user can self-host a companion to automate notices and delivery.

Entry for **#cryptograFREE** (RootedCON). Full plan in
`~/.claude/plans/quiero-participar-en-este-parallel-sketch.md`.

**Dates that rule:** proposal by email until **28 Dec 2026** · working MVP on
**10 Feb 2027**.

## Read this before acting

1. **`docs/adr/README.md`** — the decisions already made. If what you are about
   to do conflicts with an `accepted` ADR, do not do it: propose an ADR that
   supersedes it and explain what changed. Contradicting an accepted decision
   without leaving a trace is how a project becomes incoherent.
2. **`make board`** — what is in flight and in which state.
3. **The task you are about to touch** — `make show T=T-NNN`.

## House rules

* **Everything is written in English** (ADR 0010): code, comments, test names,
  commit messages, ADRs, tasks. Existing task logs stay as written — they are
  append-only.
* **Only essential comments** (ADR 0011). Code and tests are the documentation.
  A comment earns its place when it says something the code cannot: a reason, a
  non-obvious risk, a pointer to an RFC or an ADR. Never narrate the line below.
* **No references to project history a newcomer cannot know.** Not "the
  original demo", not "the previous prototype". Describe the property, not
  where it came from.
* **Every command goes through `make`.** If one does not exist, add it instead
  of reinventing it. Nothing runs outside the container.
* **Dates come from `make now`**, never from your head.

## The four contest rules

They are eliminatory. Every technical decision is measured against them:

1. **Permanent open source** — MIT, irrevocable publication, RootedCON mirror.
   What gets published can never be withdrawn.
2. **Cross-platform** — Windows, macOS and Linux, with verifiable binaries and
   a documented reproducible build.
3. **For non-technical people** — simple install and use, user documentation.
4. **Always legal** — no exploiting vulnerabilities or third-party systems.

Judging criteria, **in their published order of weight**: privacy impact ›
**ease of use** › technical quality › category coverage › documentation and
verifiability. Usability outweighs technical quality: keep that in mind when
deciding where to spend effort.

## The three agents

Work moves between three roles that **deliberately do not overlap**:

| Agent | Does | Does not |
|---|---|---|
| `planner` | Defines tasks with a verifiable DoD, proposes ADRs | Write code |
| `implementer` | Implements the task, writes tests | Decide the work, approve it |
| `verifier` | Runs every DoD criterion and approves or returns | Fix what it verifies |

The `verifier` **has no write tools**. That is deliberate: whoever verifies
cannot fix, because then they stop being independent.

**Each agent does its own part.** The main session orchestrates: it delegates
to `planner`, `implementer` and `verifier` through the Agent tool and does not
do their work itself. Definitions in `.claude/agents/`.

Use a **git worktree** when work needs isolating from the current workspace.

### The flow

```
backlog ──ready──> ready ──start──> in-progress ──submit──> review ──pass──> done
                     ↑                                         │
                     └──────────────fail───────────────────────┘

any state ──block──> blocked ──unblock──> ready
```

Every transition goes through `make`, which records it in the task log and moves
the file with `git mv`. Project history lives in git.

## Tasks

One JSON file per task under `docs/tasks/<state>/T-NNN.json`.
**The directory is the state.** Format in `docs/tasks/SCHEMA.md`.

The **DoD is the contract**: every criterion carries an exact command that
proves it, and that command must **fail independently of the others**. A
criterion must also **die if you break what it verifies** — one that passes
with the feature disabled is decorative.

Every task also carries a `manual_check`: the commands the human runs to see
the work themselves, and what to expect. When a task closes, hand that script
over in the chat.

```sh
make board                      # board
make show T=T-003               # task detail
make verify T=T-003             # run its DoD
make validate-tasks             # check the schema
```

## Decisions (ADR)

[MADR](https://adr.github.io/madr/) format under `docs/adr/`. An architectural
decision is not settled inside a task: it is written as an ADR, approved, and
only then implemented.

```sh
make adr                        # list with statuses
make new-adr N=kebab-title      # create from template
```

Standing decisions, in short:

- **0001** MIT, and what gets published is irreversible
- **0002** Tauri + Rust
- **0003** Everything in containers, nothing installed on the machine
- **0004** **Never implement your own cryptography.** Orchestrate audited
  primitives and verify them against official test vectors
- **0005** Two activation mechanisms (custodians as the clock + minimal DMS),
  sharing quorum, delay and veto
- **0006** Tasks as versioned JSON, not SQLite or Linear
- **0007** Offline-capable core with no trusted operator; defines what stays out
  of the contest entry
- **0008** (`proposed`) Companion **self-hosted by the user** (one-command
  Docker): delivers shares, notifies the veto window, multichannel DMS with the
  user's own credentials, and reminds them to verify shares.
  **Hard rule: the manual path is first class** — the companion automates what
  could already be done by hand, it does not unlock anything new. Not
  implemented until it reaches `accepted`
- **0009** vsss-rs for threshold sharing
- **0010** English as the project language
- **0011** Code and tests are the documentation

## Commands

`make help` lists them all. The daily ones:

```sh
make check          # format + lint + tests + harness + task schema
make test           # Rust tests
make lint           # clippy with -D warnings
make rules          # the contest rules that are checkable by command
```

## GitHub

All GitHub work goes through `gh` (authenticated as `mangelsnc`).
`make pr N="title"` · `make pr-status` · `make ci`.

The repository is **not public yet**: it depends on closing T-005, the boundary
of what gets published irrevocably. Do not publish it without that
confirmation.

## Conventions

- Cryptographic errors are deliberately opaque: they do not distinguish a wrong
  password from tampered data.
- Tests run against **official test vectors**, not only against themselves. A
  system can be perfectly self-consistent and wrong — that already happened
  here once.
- Without an external audit, **claim no strong guarantees**. Be explicit about
  what has not been verified.
- The core (`crates/core`) **never** gains network dependencies: network
  capability lives in a separate crate so the separation is structural rather
  than a promise. `make check-no-network` checks it.
