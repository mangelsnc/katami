# Open questions for the owner

Every decision that waits on the owner, in one place. This file is an
**index**: each question lives in its source (an ADR section or a task log),
and the source stays authoritative. If the two disagree, the source wins and
this file is corrected.

## How this file is maintained

* **One entry per question**, with a stable id (`Q-NNN`). Ids are never reused
  and entries are never deleted.
* **Whoever records a question that waits on the owner adds it here** in the
  same change, with the next free id. That is usually the planner; a verifier
  report that leaves a manual criterion open (ADR 0014) also lands here.
* **When the owner answers**, the entry gets an `Answer` line with the answer
  (verbatim where possible) and the date from `make now`, and its status becomes
  `answered`. The entry stays in the file.
* **The decision then lands in its home**, not here:
  * an ADR: its text and `status`, plus the index in `docs/adr/README.md`
    (`make check-adr-index` must stay green);
  * a task: a log entry through `make note T=T-NNN A=human N="..."`, or the
    transition the answer calls for, through `make`;
  * a manual criterion: closed by the owner per ADR 0014, never by an agent.
* An answer that changes a task's DoD or an ADR is applied by the role that owns
  that artefact (planner for tasks and ADRs). Recording the answer here does not
  apply it.

Recommendations below are the planner's. They are not decisions.

## Index

| Id | Question | Blocks | Status |
|---|---|---|---|
| Q-001 | Accept ADR 0018 (self-hosted web application)? | T-023, T-025, T-035; supersession of 0007, 0008 | open |
| Q-002 | Accept ADR 0019 (Rust server, embedded frontend, container image)? | T-025 and everything after it; supersession of 0002 | open |
| Q-003 | Accept ADR 0017 (Vue + TypeScript + Vite, English and Spanish)? | T-026 and every screen task | open |
| Q-004 | Accept ADR 0015 (vault model)? | T-023 and its dependants | open |
| Q-005 | Accept ADR 0016 (check-in pipeline)? | T-030 to T-033, T-037; supersession of 0005 | open |
| Q-006 | ADR 0015 assumption 1: the vault password is the owner's key to the contents | T-023's DoD | open |
| Q-007 | ADR 0015 assumption 2: shares reach heirs by the owner's hand | T-023, T-028 | open |
| Q-008 | ADR 0015 assumption 3: heirs unlock in one sitting | T-022, T-034 | open |
| Q-009 | ADR 0016 assumption 1: the cycle restarts from the click | T-031 | open |
| Q-010 | ADR 0016 assumption 2: meaning of `frequency` and `reminders` | T-030, T-031 | open |
| Q-011 | ADR 0016 assumption 3: opening the link shows a confirmation button | T-032 | open |
| Q-012 | ADR 0016 assumption 4: an undelivered pipeline does not activate | T-031, T-037 | open |
| Q-013 | ADR 0016 assumption 5: a check-in after activation closes unlock | T-033 | open |
| Q-014 | Which mail and SMS providers first? | Real delivery in the MVP | **answered 2026-10-25**: Resend and generic SMTP, both at launch. SMS not decided |
| Q-015 | T-006: close manual criteria 3 and 5 as superseded? | T-006 done; ADR 0008 status; Q-017 | **closed 2026-10-23**: neither. T-006 is retired, so there is nothing left to judge |
| Q-016 | T-017: retire it? | Backlog hygiene; depends on Q-005, Q-023 | **closed 2026-10-23**: yes, retired. ADR 0016 removed local custodian verification |
| Q-017 | T-018: keep, retarget or retire? | Backlog hygiene; depends on Q-015, Q-023 | **closed 2026-10-23**: retired with T-006, whose criterion it existed to repair |
| Q-018 | T-019 and T-020: pass as historical, fail, or rewrite? | Both tasks in `review` | open |
| Q-019 | T-005: re-confirm the publication boundary under the new trust claim? | Making the repository public | open |
| Q-020 | Hosting for a non-technical owner: accepted risk or a decision? | T-036; contest rule 3 | **answered 2026-10-24**: Docker, three commands through `make`; ADR 0022, T-052 |
| Q-021 | "Windows and macOS through Docker Desktop": accepted risk for rule 2? | ADR 0019 acceptance; the submission | open |
| Q-022 | The plan file named in CLAUDE.md does not exist: drop or restore? | Planner step 2 | open |
| Q-023 | How is a task retired? No transition exists | Q-016, Q-017 | **closed 2026-10-23**: `make retire T=... N="reason"`, a terminal state needing a stated reason |
| Q-024 | Three pre-ADR 0014 manual criteria on done tasks: close or leave? | Nothing; clears three validator warnings | open |
| Q-025 | Accept ADR 0020 (mutation testing required of the engine, on its own cadence)? | T-041, T-042, T-043 | **closed 2026-10-24**: accepted. T-041 and T-043 unblocked |
| Q-026 | Accept ADR 0021 (when a criterion is manual: people and omissions, not claims about the code)? | T-048; T-045 criterion 4, which blocks the queue | open |
| Q-027 | Accept ADR 0022 (Docker is the install path, the owner is technical by self-selection)? | T-052; T-036; amends 0019 | **closed 2026-10-24**: accepted. T-052 readied |
| Q-028 | Reachability: how does the instance get a public HTTPS address? | T-036; contest rule 3; the heirs' and check-in links | open |
| Q-029 | Should ADR 0020 rule 3's sensitive-path list be a governed artefact (an ADR) rather than a tested list in a script? | T-043 criterion 15; any future engine file | **answered 2026-10-25**: (a), the tested list, plus a note in ADR 0020 |

## ADRs awaiting acceptance

### Q-001 Accept ADR 0018: a self-hosted web application, operated only by its owner

* **Question:** Accept ADR 0018 as written, including its restated trust model
  ("the only operator is the owner's own instance", which is trusted with the
  shares and the plaintext at unlock)?
* **Options:** accept · amend first (say what) · reject.
  **Recommended: accept.** It records the owner's own product decision; what it
  adds is the accounting of what is lost, which the project must state before
  publishing.
* **Recorded in:** `docs/adr/0018-self-hosted-web-application.md` (status
  `proposed`); index row in `docs/adr/README.md`.
* **Blocks:** T-023, T-025 and T-035 (their notes say "do not move to ready until
  ADR 0018 is accepted"). On acceptance, ADR 0007 becomes `superseded by 0018`;
  ADR 0008 follows only after T-006 is `done` (see Q-015).
* **Status:** open

### Q-002 Accept ADR 0019: a Rust server with an embedded web frontend

* **Question:** Accept ADR 0019: one Rust binary serving the API and the built
  frontend, shipped as one reproducible container image?
* **Options:** accept · amend · reject. **Recommended: accept**, together with an
  explicit answer to Q-021, which is the risk it names.
* **Recorded in:** `docs/adr/0019-rust-server-with-embedded-web-frontend.md`.
* **Blocks:** T-025 (gated on 0018 and 0019), and through it T-027, T-028,
  T-030 and everything downstream. On acceptance ADR 0002 becomes
  `superseded by 0019`.
* **Status:** open

### Q-003 Accept ADR 0017: frontend stack, in English and Spanish

* **Question:** Accept ADR 0017, including its scoped exception to ADR 0010 for
  the Spanish translation catalogue?
* **Options:** accept · amend · reject. **Recommended: accept.** It records the
  owner's own choice ("Vue + TypeScript + Vite", "Both languages").
* **Recorded in:** `docs/adr/0017-frontend-stack-for-the-web-application.md`.
* **Blocks:** T-026 ("do not move to ready until ADR 0017 is accepted"), and
  every screen task after it (T-027 to T-029, T-032, T-034, T-037).
* **Status:** open

### Q-004 Accept ADR 0015: vault model

* **Question:** Accept ADR 0015: per-vault data key, wrapped under a vault
  password that is never stored, split among heirs, destruction key verified by
  hash?
* **Options:** accept · amend · reject. **Recommended: accept once Q-006 to
  Q-008 are answered**; if any assumption is read differently, the ADR changes
  first.
* **Recorded in:** `docs/adr/0015-vault-model-and-what-heirs-hold.md`.
* **Blocks:** T-023 (gated on 0015 and 0018), and through it T-024, T-028,
  T-029, T-033, T-034.
* **Status:** open

### Q-005 Accept ADR 0016: check-in pipeline for the dead man's switch

* **Question:** Accept ADR 0016, which replaces ADR 0005's custodian renewals,
  delay and veto with a check-in pipeline run by the instance?
* **Options:** accept · amend · reject. **Recommended: accept once Q-009 to
  Q-013 are answered.** Note the stated cost: ADR 0005's separate delay and veto
  window disappear; the pipeline is the delay and a check-in is the veto.
* **Recorded in:** `docs/adr/0016-check-in-pipeline-for-the-dead-mans-switch.md`.
* **Blocks:** T-030 ("do not move to ready until ADR 0016 is accepted"), and
  through it T-031, T-032, T-033, T-037. On acceptance ADR 0005 becomes
  `superseded by 0016` and T-017 becomes retirable (Q-016).
* **Status:** open

## Assumptions inside the proposed ADRs

### Q-006 The vault password is the owner's key to that vault's contents

* **Question:** Is the generated per-vault password the key that unwraps the
  vault's data key, needed to add, read and delete documents, with the instance
  login opening no vault by itself?
* **Options:** P1, yes · P2, a second login step with a stored verifier · P3, a
  secret heirs need besides their shares. **Recommended: P1**, the only reading
  under which "not stored anywhere in the app" is literally true.
* **Recorded in:** ADR 0015, `### Assumptions for the owner to confirm`, item 1.
* **Blocks:** T-023's DoD (its notes: "if the owner reads the vault password
  differently, this DoD changes first").
* **Status:** open

### Q-007 Shares reach heirs by the owner's hand

* **Question:** Are shares shown and downloadable once at vault creation, for the
  owner to hand over personally, with the instance never sending a share by email
  or SMS?
* **Options:** yes · the instance also delivers shares. **Recommended: yes.**
  Delivery by the instance would put every share through a third-party provider.
* **Recorded in:** ADR 0015, `### Assumptions for the owner to confirm`, item 2.
* **Blocks:** T-023, T-028 (the one-time secrets screen).
* **Status:** open

### Q-008 Heirs unlock in one sitting

* **Question:** Do heirs enter all their shares on one page and submit together,
  rather than each submitting separately over time?
* **Options:** one sitting · asynchronous collection stored on the instance.
  **Recommended: one sitting.** It matches "get together to put their keys" and
  keeps shares off the instance's disk.
* **Recorded in:** ADR 0015, `### Assumptions for the owner to confirm`, item 3.
* **Blocks:** T-022 (unordered set of heir inputs), T-034 (unlock page).
* **Status:** open

### Q-009 The check-in cycle restarts from the click

* **Question:** After a check-in, is the next request one first-step `frequency`
  later (R1), rather than on a fixed calendar grid (R2)?
* **Options:** R1 relative · R2 fixed. **Recommended: R1**: the safety margin
  becomes one number the owner configures.
* **Recorded in:** ADR 0016, `### Assumptions for the owner to confirm`, item 1.
* **Blocks:** T-031 (encodes assumptions 1, 2 and 4).
* **Status:** open

### Q-010 What `frequency` and `reminders` mean

* **Question:** Is `frequency` "how often the active step sends" for every step
  (and the interval between cycles for the first), and are `reminders` offsets
  before the end of the grace period?
* **Options:** as stated · another reading (say which). **Recommended: as
  stated.**
* **Recorded in:** ADR 0016, `### Assumptions for the owner to confirm`, item 2.
* **Blocks:** T-030 (configuration validation), T-031.
* **Status:** open

### Q-011 Opening the link shows a confirmation button

* **Question:** Does only pressing a button on the check-in page count, not
  merely opening the link?
* **Options:** button · the GET itself checks in. **Recommended: button.** Mail
  security gateways open links on their own and would check in for a dead owner.
* **Recorded in:** ADR 0016, `### Assumptions for the owner to confirm`, item 3.
* **Blocks:** T-032.
* **Status:** open

### Q-012 An undelivered pipeline does not activate

* **Question:** If no provider accepted a single message in a cycle, does the
  instance start again and show the failure, instead of notifying the heirs?
* **Options:** do not activate · activate anyway. **Recommended: do not
  activate.** It trades a delayed activation for never declaring dead someone the
  instance never reached.
* **Recorded in:** ADR 0016, `### Assumptions for the owner to confirm`, item 4.
* **Blocks:** T-031, T-037 (failed sends on the dashboard).
* **Status:** open

### Q-013 A check-in after activation closes the unlock pages

* **Question:** If the owner checks in after activation, do the unlock pages
  close again (an unlock already completed cannot be undone)?
* **Options:** close · stay open once activated. **Recommended: close.**
* **Recorded in:** ADR 0016, `### Assumptions for the owner to confirm`, item 5.
* **Blocks:** T-033.
* **Status:** open

### Q-014 Which mail and SMS providers to support first

* **Question:** Which provider implementation comes first?
* **Options:** generic SMTP with the owner's own mail account · a transactional
  mail API · an SMS gateway · none before the MVP (outbox only).
  **Recommended: generic SMTP first**, because it works with any mail account the
  owner already has and names no vendor; SMS after the MVP. **Outbox only is not
  a real option for the MVP**: the outbox delivers nothing, so the switch would
  never reach the owner or the heirs.
* **Answered 2026-10-25:** **two mail providers at launch -- Resend and
  generic SMTP.** More are expected: ADR 0016 already models providers as a
  declared set with an `id` and a `type`, so these two are the first
  implementations of that interface and not a closed list. SMS is not decided
  and is not needed for the MVP.
* **Why two and not one, in the owner's framing:** Resend is a vendor. Generic
  SMTP is the escape hatch -- an owner who already has a mail account uses it
  and opens an account nowhere. That matters for contest rule 3, since Resend
  alone would make "sign up with a third party" a mandatory install step for a
  non-technical owner.
* **What each costs, recorded so the install guide and the trust model carry
  it:** with Resend, the heirs' addresses and the timing of an activation pass
  through a vendor that learns the switch has fired and who was told. With
  SMTP, nothing is delivered until the owner supplies a host, a port and
  credentials their mail account allows, which is harder to configure and often
  blocked on consumer accounts. Neither is free of a third party unless the
  owner runs their own mail server. T-036 has to carry whichever path the owner
  picks, and `README.md` says what the provider sees.
* **Recorded in:** ADR 0016, `## More Information` ("Still open, and not decided
  here"); T-030 notes.
* **Blocks:** real delivery in the MVP of 10 Feb 2027. **No task exists yet for
  any real provider**; one is created once this is answered.
* **Status:** open

## Tasks waiting on the owner

### Q-015 T-006: close its manual criteria as superseded

* **Question:** T-006 is in `review` with two manual criteria (3: each manual
  equivalent reaches the same outcome; 5: the metadata table is complete and
  honest) that describe the companion design ADR 0018 withdraws. Close them as
  "not judged, superseded" so the verifier can pass T-006 on its automated
  criteria?
* **Options:** close as superseded (the proposed resolution) · judge the tables
  anyway · fail T-006 back. **Recommended: close as superseded**, with that
  reason in each criterion's `resolved_by`. It records honestly that ADR 0008 was
  accepted by the work and never confirmed by the owner. Only after T-006 is
  `done` does ADR 0008 become `superseded by 0018`; doing it earlier breaks
  criterion 1.
* **Recorded in:** ADR 0018, `## More Information`, paragraph **T-006 and ADR
  0008**; T-006 log, planner note of 2026-10-18T18:32:16Z.
* **Blocks:** T-006 reaching `done`; ADR 0008's status change; Q-017.
* **Outstanding manual criteria (ADR 0014):**

  | # | What to check | How | Expected |
  |---|---|---|---|
  | 3 | Each manual equivalent reaches the same outcome | Read `docs/adr/0008-self-hosted-companion.md`, section `### Manual equivalence` | Either judge each row, or close as "not judged, superseded by ADR 0018" |
  | 5 | The metadata table is complete and honest | Same file, section `### Observed metadata` | Either judge what is missing, or close as "not judged, superseded by ADR 0018" |

* **Status:** open

### Q-016 T-017: retire it

* **Question:** T-017 (signed-renewal format and custodian disagreement) designs
  ADR 0005's open items, which ADR 0016 removes. Retire it?
* **Options:** retire once ADR 0016 is accepted · keep. **Recommended: retire
  after Q-005**, by whatever mechanism Q-023 settles.
* **Recorded in:** T-017 log, planner note of 2026-10-18T18:32:17Z; ADR 0008
  `## More Information` names T-017 as the carrier of those items.
* **Blocks:** nothing on the critical path; it holds two manual criteria that
  would otherwise wait on the owner forever.
* **Status:** open

### Q-017 T-018: keep, retarget or retire

* **Question:** T-018 hardens T-006's table criteria, which prove a table exists
  rather than the right one. Its subject is withdrawn by ADR 0018, but the
  weakness is general. Keep, retarget at a live ADR table, or retire?
* **Options:** keep as written (stops making sense once ADR 0008 is superseded) ·
  retarget · retire. **Recommended: retire**, and carry the lesson into
  `docs/tasks/README.md` so the next task that checks a table does not repeat the
  pattern. No live criterion uses the weak pattern once T-006 closes, so 2 h of
  budget buys no current protection.
* **Recorded in:** T-018 log, planner note of 2026-10-18T18:32:17Z.
* **Blocks:** nothing on the critical path. Depends on Q-015 and Q-023.
* **Status:** open

### Q-018 T-019 and T-020: the Spanish guides that describe the offline design

* **Question:** `docs/guia-usuario.html` and `docs/documentacion-tecnica.html`
  (and their PDFs) are in `review` and describe the offline core and the
  companion as the design. T-020 criterion 6 even requires the companion's "two
  powers" to be stated. Pass them, fail them, or rewrite them?
* **Options:**
  * pass as a historical record of the desktop design, and open a new task to
    rewrite both to the web model once ADR 0018 is accepted;
  * fail both now and rewrite under the same ids (their DoDs then change, since
    T-020 criterion 6 checks a withdrawn property);
  * withdraw both documents.

  **Recommended: pass as historical plus a new rewrite task**, gated on Q-001
  and done before publication. Their criteria were true of the design when
  written; what is stale is the design, not the work.
* **Recorded in:** T-019 and T-020 (state `review`, no manual criteria); T-035
  `scope.out` ("their fate is the owner's decision") and notes.
* **Blocks:** both tasks in `review`; the verifier can pass them on command
  criteria alone, so this needs an answer before the verifier is invoked.
* **Status:** open

### Q-019 T-005: re-confirm the publication boundary

* **Question:** T-005 settled the boundary on 2026-09-10 ("100% open source,
  nothing reserved, publication deferred") while the README and ADR 0007 claimed
  no trusted operator. ADR 0018 drops that claim. Is the boundary unchanged, and
  is publication now also gated on the README rewrite?
* **Options:** re-confirm as is · re-confirm and gate publication on T-035 ·
  reopen the boundary. **Recommended: re-confirm and gate on T-035**, recorded as
  a `make note` on T-005. ADR 0018 already says the project must stop claiming
  "nobody can read your secrets" before it is published, and what is published
  cannot be withdrawn (ADR 0001).
* **Recorded in:** T-005 (done, manual criterion 4 confirmed 2026-09-10); ADR
  0018 `### Consequences`, the criterion 1 bullet; CLAUDE.md `## GitHub`.
* **Blocks:** making the repository public.
* **Status:** open

## Risks that need an explicit stance

### Q-020 Hosting difficulty for a non-technical owner

* **Question:** The instance needs Docker, an always-on machine and a public
  HTTPS address (ADR 0018, ADR 0019 `### How rule 3 is approached`). Is that an
  accepted risk to be documented, or does the project pick one supported hosting
  path?
* **Options:** accept and document generally in T-036 · decide one supported
  path (for example a home machine behind a tunnel, or a rented server with
  automatic certificates) in a new ADR before T-036 is readied.
  **Recommended: decide one path in an ADR.** Rule 3 is eliminatory and ease of
  use is the second judging criterion; T-036's manual criterion asks whether a
  non-technical owner can follow the guide alone, which a guide covering every
  path cannot pass.
* **Recorded in:** ADR 0018 `### Consequences` ("hosting guidance is open
  work"); ADR 0019 `### How rule 3 is approached`; T-036.
* **Blocks:** T-036; contest rule 3.
* **Answer (2026-10-24, the owner, verbatim):**

  > "Docker. I want a Docker image, buildable by makefile, startable by
  > makefile. Three commands a nine-year-old could run without trouble. Every
  > portability and deployment problem gets solved with Docker."

  And, when told Docker Desktop is itself a barrier for a non-technical person:

  > "Given the nature of these applications, nobody without a minimum of
  > technical knowledge is going to use them. It is like trying to build a
  > surgical robot a cat could use."

* **Applied in:** `docs/adr/0022-docker-as-the-install-path.md` (status
  `proposed`, index row added) and T-052, which implements the three commands.
  The answer settles **build and run only**; reachability over HTTPS was not
  decided and continues as Q-028.
* **Status:** answered

### Q-021 Rule 2 met through Docker Desktop, not native binaries

* **Question:** ADR 0019 meets "Windows, macOS and Linux" by running the
  container under Docker Desktop, and notes a jury may read rule 2 as asking for
  native binaries. Accept that risk, or plan native binaries?
* **Options:** accept and state it in the submission · ask the organisers how
  they read rule 2 · plan native binaries (a macOS one needs a macOS build host,
  which ADR 0003 does not allow). **Recommended: ask the organisers**, with the
  proposal email due 28 Dec 2026, and accept the risk until they answer.
* **Recorded in:** ADR 0019, `### How rule 2 is met` (the native binaries
  paragraph) and `### Consequences`.
* **Blocks:** ADR 0019 acceptance (Q-002); the submission's rule 2 claim.
* **Status:** open

## Process

### Q-022 The plan file named in CLAUDE.md does not exist

* **Question:** CLAUDE.md points to
  `~/.claude/plans/quiero-participar-en-este-parallel-sketch.md`, and the
  planner's definition (`.claude/agents/planner.md`, step 2) reads a plan from
  `~/.claude/plans/`. No such plan exists there. Drop the reference or restore
  the file?
* **Options:** restore the file (if the owner has it) · drop the reference and
  treat the ADRs plus the board as the plan · move a plan into the repository.
  **Recommended: drop it**, since the ADRs and tasks were rewritten on 2026-10-18
  and an outside plan would now describe the withdrawn design. A plan outside
  the repository is also invisible to anyone who clones it.
* **Recorded in:** CLAUDE.md, opening section; `.claude/agents/planner.md`,
  `## Before writing anything`, item 2.
* **Blocks:** nothing directly; the planner's step 2 currently cannot be done.
* **Status:** open

### Q-023 How a task is retired

* **Question:** Q-016 and Q-017 recommend retiring tasks, but the workflow has
  no transition for it: the states are backlog, ready, in-progress, review, done
  and blocked, and `done` means the DoD passed (the validator rejects a `done`
  task with an unresolved manual criterion). `docs/tasks/README.md` says "close
  it as obsolete with the reasoning in the log" without saying how. How?
* **Options:** `git rm` the file, with the reason in the commit message (history
  keeps it) · add a terminal `retired` state with its own `make` target, through
  an ADR amending ADR 0006 · leave such tasks in `backlog` with a note.
  **Recommended: a `retired` state through an ADR**, because tasks withdrawn by
  a change of design will recur and should stay visible on the board.
* **Recorded in:** `docs/tasks/SCHEMA.md` (states); `docs/tasks/README.md`
  ("close it as obsolete"); found while indexing Q-016 and Q-017.
* **Blocks:** Q-016, Q-017.
* **Status:** open

### Q-024 Manual criteria on done tasks closed before ADR 0014

* **Question:** Three `done` tasks were closed by the verifier before ADR 0014
  made manual criteria the owner's: T-004 criterion 10 (nothing in the crate
  claims VSS or dishonest-dealer protection), T-007 criterion 5 (the corrected
  ADR 0009 argument is true and coherent), T-011 criterion 3 (the
  `material_digest` rustdoc names the pair it protects and warns it is not a
  commitment). `make validate-tasks` warns about each. Close them, or leave them?
* **Options:** leave them (the harness exempts them on purpose: a new rule does
  not invalidate work verified with evidence) · the owner judges each and records
  `resolved_by`. **Recommended: leave them**, unless the owner wants the warnings
  gone; if so, T-004 criterion 10 is the one worth reading, since it guards a
  claim that will be published.
* **Recorded in:** `scripts/tasks.py` (`PRE_0014_TASKS`); the three task files
  under `docs/tasks/done/`; `make validate-tasks` warnings.
* **Blocks:** nothing.
* **Status:** open
* **Note (2026-10-23, planner):** T-048 automates two of these three criteria —
  T-004 criterion 10 and T-011 criterion 3 — without editing either closed task,
  per ADR 0021. If T-048 lands, the claims they guard are proved by a test on
  every run, which is stronger than a one-off reading and may make "leave them"
  the easy answer. T-007 criterion 5 is unaffected: it judges whether a written
  argument is coherent, which stays manual.

### Q-025 Accept ADR 0020: mutation testing required of the cryptographic engine

* **Question:** Accept ADR 0020 as written? It splits the owner's requirement in
  two: `make mutants` stays the audit tool outside `make check` (the owner's
  cadence decision, unchanged), and a separate `make mutants-gate` over
  `crates/core` and `crates/store` makes the coverage **required** — it fails
  when a surviving mutant is not in `docs/mutants-accepted.txt`. The part most
  worth the owner's judgement is whether that accepted-survivors file is worth
  its maintenance. The ADR argues it is, under three rules: every line carries a
  reason, the gate fails on anything not listed, and **no line may ever sit in a
  security-relevant path** (constant-time comparison, associated data, salt, key
  derivation, threshold validation). Rule 3 is what bounds the file; rules 1 and
  2 only make it honest.
* **Options:** accept · accept without the gate, leaving `make mutants` as a
  periodic audit whose findings become tasks · accept with the gate but no
  accepted-survivors file, requiring zero survivors in the engine · reject.
  **Recommended: accept.** A one-off audit decays, which is the failure mode the
  engine cannot afford. Requiring literally zero survivors was considered and
  rejected: some mutants are unviable or genuinely unobservable (a `Debug`
  rendering), and a rule that cannot be met is a rule that gets suspended.
* **Recorded in:** `docs/adr/0020-mutation-testing-for-the-engine.md` (status
  `proposed`); index row in `docs/adr/README.md`.
* **Blocks:** T-041, T-042 and T-043 (their notes say they wait on this).
  T-042 is the least blocked of the three — it writes hand-written criteria for
  four mutations already found by hand, which stand on their own whatever the
  owner decides about the tool.
* **Status:** open

### Q-026 Accept ADR 0021: when a criterion is manual

* **Question:** Accept ADR 0021? It answers a question ADR 0014 left open. ADR
  0014 says **who** closes a manual criterion (the owner); 0021 says **when** a
  criterion should be manual at all: *a criterion is manual when what is judged
  is whether a person understands something, or whether a document is missing
  something. A claim about the code is proved by the code.* The wording is the
  owner's own, recorded on 2026-10-23. The ADR adds the boundary case worth the
  owner's attention: whether a required sentence is **present** is automated,
  whether a document is **complete** stays manual, and a criterion mixing the
  two should be split.
* **Options:** accept · amend the boundary (say where) · reject and keep every
  claim-about-the-code criterion manual. **Recommended: accept.** The rule is
  not a relaxation: it moves work from a human reader to a test that runs every
  time, and the failure it is written against is real — the T-023 verifier read
  the "160 random bits" claim, said it derived it, and was wrong; T-045 computed
  100. It also shortens the owner's queue without touching their authority over
  what genuinely needs judgement.
* **Recorded in:** `docs/adr/0021-when-a-criterion-is-manual.md` (status
  `proposed`); index row in `docs/adr/README.md`.
* **Blocks:** nothing hard. T-048 implements it and can proceed on the
  owner's stated decision, but the ADR should not become `accepted` without
  this answer. Interacts with Q-024: T-048 automates two of that question's
  three criteria.
* **Status:** open

### Q-027 Accept ADR 0022: Docker is the install path

* **Question:** Accept ADR 0022, which makes the owner's install a Docker image
  driven by three `make` targets, and states as a decision driver that the owner
  persona is **technical by self-selection**, so the install may assume a
  container runtime and a terminal?
* **Options:** accept · amend · reject. **Recommended: accept.** It records the
  owner's own decision of 2026-10-24 (Q-020). What the ADR adds is the
  accounting: it states Docker Desktop plus a terminal as an **accepted cost**
  against rule 3 and the ease-of-use criterion rather than omitting it, fixes
  the heirs' no-install browser path as a constraint, and separates what the
  decision solves (build and run) from what it leaves open (reachability,
  Q-028).
* **Recorded in:** `docs/adr/0022-docker-as-the-install-path.md` (status
  `proposed`); index row in `docs/adr/README.md`.
* **Blocks:** T-052, which stays in `backlog` until this is accepted; T-036's
  install guide, which cannot be written against an undecided path.
* **Status:** open

### Q-028 Reachability: how the instance gets a public HTTPS address

* **Question:** ADR 0022 settles building and running the instance, but not
  reaching it from the internet. Check-in links and the heirs' unlock links are
  opened from mail clients anywhere, so the instance needs a public address and
  a certificate. Which path does the project support and document?
* **Options:** a rented server with automatic certificates (for example a small
  VPS and a proxy that obtains them) · a home machine behind a tunnel · the
  owner's existing reverse proxy, documented generically · support more than
  one. **Recommended: pick exactly one supported path and document it end to
  end**, for the same reason Q-020 was answered with one: T-036's manual
  criterion asks whether an owner can follow the guide alone, which a guide
  covering four paths cannot pass. A second path can be added later as "also
  possible" once the first is proven.
* **Recorded in:** `docs/adr/0022-docker-as-the-install-path.md`,
  `### What this decision does not solve: reachability`; ADR 0018
  `### Consequences`.
* **Blocks:** T-036 in full (the HTTPS section); contest rule 3's harder half.
  It does **not** block T-052: the three commands work on `localhost`.
* **Status:** open

### Q-029 ADR 0020 rule 3: is the sensitive-path list a governed artefact?

* **Question:** ADR 0020 rule 3 forbids accepting a surviving mutant in a
  security-relevant path, and names them in prose: constant-time comparison,
  associated data, salt generation, key derivation, threshold validation. The
  script that enforces it, `scripts/check_mutants_accepted.py`, turns that
  prose into an enumerated `SENSITIVE_FILES` list. T-041's verification found
  the enumeration incomplete: `crates/store/src/vault.rs:78` (the mutant that
  would seal **every vault under the same all-zero data key**, which the
  survivor map itself calls out), `crates/core/src/bundle.rs:67` and
  `crates/core/src/recovery.rs:10` can each be added to
  `docs/mutants-accepted.txt` with a one-word reason and the check still exits
  zero. Nothing is accepted in those paths today, so the file is honest now;
  the exposure is that rule 3 would not stop it later. Does closing this gap
  need an ADR superseding 0020, or is extending the script's list under test
  enough?
* **Options:** (a) extend the list in the script and hold it with a test, no
  ADR · (b) write an ADR superseding 0020 that restates rule 3 with the fuller
  enumeration · (c) rewrite rule 3 in 0020 to name a *property* the script
  derives, rather than any list. **Recommended: (a)**, and T-043 is planned
  that way. The decision in rule 3 does not change — its principle already
  covers these paths in spirit; what is incomplete is the implementation's
  list. A superseding ADR would restate a correct rule with three more
  filenames, spend an acceptance cycle on a list that grows again with the
  next engine file, and set the precedent that adding a path to a script is an
  architectural decision. T-043 criterion 15 makes the list code under test:
  the three paths must be refused and a benign path must still pass.
* **What would make (b) right:** if the owner wants the list itself reviewed
  and accepted rather than maintained by whoever touches the script — i.e. the
  enumeration is the governed thing, not the rule. That is a legitimate
  position for a security boundary and is why this is asked rather than
  assumed.
* **Recorded in:** `docs/tasks/backlog/T-043.json`, planner log entry of
  2026-10-25 (`THE ADR DECISION`); `docs/adr/0020-mutation-testing-for-the-engine.md`
  rule 3.
* **Blocks:** nothing. T-043 is planned under (a) and is executable as written.
  If the owner prefers (b), T-043 criterion 15 stays as it is and an ADR is
  added alongside it.
* **Answered 2026-10-25:** **(a)**, and the owner asked for the note as well.
  The list stays in `scripts/check_mutants_accepted.py`, held by T-043
  criterion 15, and ADR 0020 gains a note recording that its prose enumeration
  is not the enforced one and pointing at the script.

  The owner's reasoning, asked which of (a) and (b) is more flexible: (a) makes
  the change cheap -- a line and a test, added by whoever creates the sensitive
  file, at the moment they create it. (b) is rigid by design, which is right
  when the list must not move without review, but here the reviewer and the
  editor are the same party, so the ceremony is self-imposed. The decisive
  argument is that **what is expensive to update stays out of date**: if adding
  a path costs an acceptance cycle, the temptation is not to add it, and an
  incomplete sensitive-path list is worse than none because it reads as
  coverage. That is exactly the gap T-041 found, where the mutant sealing every
  vault under an all-zero data key could be accepted as harmless.

  What (a) does not give up: rule 3 itself -- no accepted survivor in a
  security-relevant path -- stays in ADR 0020, accepted and governed. Only its
  enumeration moves to code, under a test that fails if those paths are ever
  accepted.
* **Status:** **closed 2026-10-25** -- (a) with the ADR note. T-043 proceeds as
  planned; the ADR note is a separate small change.
