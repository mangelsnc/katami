# Eternia

**Threshold social recovery**: split a secret among people you trust so that no
single one of them can read it, and a large enough group can recover it. It is
a **web application each owner hosts themselves** (ADR 0018, proposed): the
owner's instance stores the vaults encrypted, runs the dead man's switch, and
serves the heirs an unlock page once it activates. The only operator is the
owner's own instance, and it sees the shares and the plaintext at unlock.
The offline-capable core with no trusted operator (ADR 0007) is being
superseded and no longer describes the direction of the project.

Entry for **#cryptograFREE** (RootedCON).

The repository lives at `Workspace/cryptografree/eternia`, alongside other
entries for the same contest. It is self-contained: the ADRs under `docs/adr/`
are the decision record, and `docs/guia-usuario.html` and
`docs/documentacion-tecnica.html` describe what exists and what is only
designed.

## Two deadlines, two different deliverables

**28 Dec 2026 — a document, not a product.** The entry is an email: a
description of the idea, the categories it acts in, a link to the repository
if code exists, and contact details. Nothing has to run. What this date needs
is a written case good enough to pass the first round, and a repository that
does not contradict it.

**10 Feb 2027 — the working MVP.** This is where the four eliminatory rules
are judged: it must run on Windows, macOS and GNU/Linux with verifiable
binaries, be usable by a non-technical person, and carry user documentation.

Do not confuse the two when deciding what to spend effort on. Polish that only
a jury reading a PDF would see belongs before December; anything that has to
*work* belongs before February, and the rules that can disqualify the entry
all live at the second date.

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
  **If it is not strictly necessary, it belongs to an ADR, the documentation or
  a test** — each of those is maintained, and a comment is not. A comment ages
  silently: `secret.rs` claimed 160 random bits while producing 100, and a
  verifier read that line, said it had derived the figure, and passed it.
  **Never let a comment be the only thing holding a security claim.** If the
  claim matters, a test holds it and the comment points at the test.
* **No references to project history a newcomer cannot know.** Not "the
  original demo", not "the previous prototype". Describe the property, not
  where it came from.
* **Every command goes through `make`.** If one does not exist, add it instead
  of reinventing it. Nothing runs outside the container.
* **Dates come from `make now`**, never from your head.
* **Questions waiting on the owner go in `docs/tasks/OPEN-QUESTIONS.md`**; keep it current when one is raised or answered (rule at its top).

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
through the Agent tool and does not do their work itself. Definitions in
`.claude/agents/`.

### When to invoke each one

Read the board and the state tells you whose turn it is:

| Board shows | Invoke | Why |
|---|---|---|
| `ready` is empty, or work needs defining | `planner` | Nothing to implement until a task exists with a verifiable DoD |
| Something in `ready` | `implementer` | One agent per task; do not batch several tasks into one agent |
| Something in `review` | `verifier` | Never approve work yourself, not even a one-line change |
| Something in `blocked` that can now move | `planner` | It re-reads the dependency and unblocks with a log entry |
| Something in `blocked` awaiting a human decision | nobody — tell the user | It is theirs to settle, not an agent's |

```
Agent(subagent_type: "implementer", prompt: "Implement T-004 ...")
```

Give the agent the task id and let it read the task itself: it must work from
`docs/tasks/`, not from your summary of it. Paraphrasing the DoD in the prompt
invites the agent to satisfy your paraphrase instead of the contract.

### Orchestrator rules

* **Delegate even when the change looks trivial.** "It is two lines" is how the
  roles start collapsing back into one.
* **Never verify your own work.** If the orchestrator implemented something, a
  `verifier` agent still has to check it.
* **One task per agent.** Never batch several tasks into one agent.
* **Merge on the verifier's OK.** When it passes every criterion, the tests
  and mutation probes hold and `make check` is green, merge the task to close
  it and open the next. **Any doubt is the owner's**: a returned task, a
  criterion the verifier would not close, a conflict whose resolution is a
  judgement call. A task with an open manual criterion is never mergeable on
  a verifier's word — that one is the owner's alone (ADR 0014).
* **Pass the verifier's findings on verbatim.** Its report is not shown to the
  user, and softening a returned verdict defeats the point of having it.
* **Hand over the `manual_check`** when a task closes, so the user can see the
  work themselves.
* **Never close a manual criterion yourself** (ADR 0014). A task with
  outstanding manual criteria stays in `review`. Say plainly that the loop is
  blocked on the owner, and end the handover with the table below.

### Parallelism: one writer per tree

**More than one agent writing at a time means each one gets its own worktree**
(ADR 0013). One writer in the main tree is fine; concurrent readers are fine.

The rule is about *writers*, not about file overlap. Disjoint file ownership is
not enough — agents in one tree also share `target/`, the task board and
`/tmp`. That is not theoretical: two agents on provably disjoint files broke
twice, once on a compiled test binary written mid-run and once on a harness
fixture that lives in the live task tree.

```sh
make worktree N=adr-fix        # ../eternia-adr-fix, branch adr-fix
make worktree-list
make worktree-clean N=adr-fix  # after merging
```

Give each agent its worktree path in the prompt and tell it to work there.
Then merge one task at a time, deliberately.

**Prefer sequential.** A worktree costs disk and a cold build cache, so
parallelism has to earn it: two genuinely independent, substantial tasks. For
two one-hour tasks the coordination costs more than it saves — run them one
after the other in the main tree.

**Never assign the same task to two worktrees.** Task state lives in the
repository (ADR 0006), so both would move it and the merge would conflict on
the log.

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

### Manual criteria block the task (ADR 0014)

A criterion is `manual` because no command can decide it. An agent may gather
evidence and recommend; **only the owner closes one**. Until they confirm, the
task stays in `review` and the loop is blocked — say so explicitly rather than
moving on.

End every such handover with this table, one row per outstanding criterion:

| # | What to check | How | Expected |
|---|---|---|---|
| 3 | Each manual equivalent reaches the same outcome | Read `docs/adr/0008-self-hosted-companion.md`, section `### Manual equivalence` | Six rows; judge whether a user following the manual column lands where the automated column would |
| 5 | The metadata table is complete and honest | Same file, `### Observed metadata` | Eleven rows; judge what is **missing**, not only whether what is there is true |

Where the check is reading a passage, name the file and the section — never
"review the ADR". Where it is a command, give the exact command and what its
output should look like.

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
- **0002** Tauri + Rust (supersession by 0019 pending)
- **0003** Everything in containers, nothing installed on the machine
- **0004** **Never implement your own cryptography.** Orchestrate audited
  primitives and verify them against official test vectors
- **0005** Two activation mechanisms (custodians as the clock + minimal DMS),
  sharing quorum, delay and veto (supersession by 0016 pending)
- **0006** Tasks as versioned JSON, not SQLite or Linear
- **0007** Offline-capable core with no trusted operator; defines what stays out
  of the contest entry (supersession by 0018 pending; the owner called it
  deprecated)
- **0008** Optional self-hosted companion with a first-class manual path
  (supersession by 0018 pending: the application itself is self-hosted, so
  there is no companion. T-006, which resolved it, still awaits the owner's
  manual criteria; ADR 0018 proposes how to close it)
- **0009** vsss-rs for threshold sharing
- **0010** English as the project language
- **0011** Code and tests are the documentation
- **0012** Share integrity by commitment, not VSS — and it is never called VSS
- **0013** More than one agent writing at a time means one worktree each
  (amended 2026-11-03: a worktree does **not** isolate the container build
  cache, only the checkout and the task board)
- **0014** Manual criteria belong to the owner; a task with one open stays in
  `review`
- **0015** Vault model: login from the config file, no accounts. A per-vault
  data key wrapped under a generated vault password shown once and never
  stored; a destruction key kept only as a verifier, unrecoverable; heirs hold
  shares of the data key, never stored on the instance; unlock is a page on the
  owner's instance that returns a zip download
- **0016** (superseded by 0023) Check-in pipeline for the dead man's switch
- **0017** Vue + TypeScript + Vite frontend, interface in English and Spanish
  (the Spanish catalogue is a scoped exception to 0010)
- **0018** (supersedes 0007 and 0008) A self-hosted web application operated
  only by its owner; states what is lost and what holds
- **0019** (supersedes 0002) A Rust server embedding the frontend, shipped as
  one reproducible container image. Its `How rule 2 is met` section is the
  operative answer to rule 2 again since 0025 was rejected
- **0020** Mutation testing is required of the cryptographic engine, on its own
  cadence
- **0021** When a criterion is manual: a person's understanding or a document's
  omissions, never a claim about the code
- **0022** Docker is the install path, and the owner is technical by
  self-selection. The only path: 0025's amendment was withdrawn when it was
  rejected
- **0023** (supersedes 0016) A final grace period, two distinct channel types,
  late cancellation, and a duress signal (clause 5 corrected by 0027)
- **0024** Nothing comparable is stored in clear, and the owner sets it from
  the interface (corrects 0023 clause 7.3, amends 0015)
- **0025** (`rejected` 2026-11-07) Native binaries per platform as the primary
  distribution path. The owner rejected it and deferred native packaging,
  possibly revisiting it in January 2027; its amendments to 0003, 0019 and 0022
  are withdrawn. **Docker remains the working and shipping path**, so the
  organisers' preference of 2026-11-03 -- that Docker preferably not be
  necessary -- is knowingly unmet: an accepted risk against eliminatory rule 2,
  not an open question
- **0026** The owner's design artifacts (design system, owner console and heir
  pages canvases) are the visual authority, and the design system's tokens are
  the only source of styling; `docs/design/pins.json` holds the pins
- **0027** An opened vault does not stay open: an unlock records nothing, every
  unlock needs the heirs' inputs again, and a check-in after activation closes
  every vault whenever it arrives (corrects 0023 clause 5)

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
  capability lives only in the server crate (`crates/server`, ADR 0019) so the
  separation is structural rather than a promise. `make check-no-network`
  checks it, and is to cover every crate except the server (T-023).
