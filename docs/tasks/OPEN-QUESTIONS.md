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
* **When the owner answers**, the entry gets an `Answer` line stating the
  decision and its reason in neutral English, with the date from `make now`,
  and its status becomes `answered`. The entry stays in the file. **No entry
  quotes what anyone said** (Q-042): what is recorded is the decision, not the
  conversation.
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
| Q-008 | ADR 0015 assumption 3: heirs unlock in one sitting | T-022, T-034, T-098 | **answered 2026-11-27**: one sitting |
| Q-009 | ADR 0016 assumption 1: the cycle restarts from the click | T-031 | open |
| Q-010 | ADR 0016 assumption 2: meaning of `frequency` and `reminders` | T-030, T-031 | open |
| Q-011 | ADR 0016 assumption 3: opening the link shows a confirmation button | T-032 | open |
| Q-012 | ADR 0016 assumption 4: an undelivered pipeline does not activate | T-031, T-037 | open |
| Q-013 | ADR 0016 assumption 5: a check-in after activation closes unlock | T-033 | open |
| Q-014 | Which mail and SMS providers first? | T-063, now ready | **answered**: mail 2026-10-25 (Resend + generic SMTP), SMS 2026-11-03 (seven.io) |
| Q-015 | T-006: close manual criteria 3 and 5 as superseded? | T-006 done; ADR 0008 status; Q-017 | **closed 2026-10-23**: neither. T-006 is retired, so there is nothing left to judge |
| Q-016 | T-017: retire it? | Backlog hygiene; depends on Q-005, Q-023 | **closed 2026-10-23**: yes, retired. ADR 0016 removed local custodian verification |
| Q-017 | T-018: keep, retarget or retire? | Backlog hygiene; depends on Q-015, Q-023 | **closed 2026-10-23**: retired with T-006, whose criterion it existed to repair |
| Q-018 | T-019 and T-020: what did "Aceptadas" mean, now that both are already retired? | nothing on the board; publication coherence | **open**: owner's intent being confirmed; neither task touched |
| Q-019 | Make the repository public? | Making the repository public | **answered 2026-11-03: no**, stays private |
| Q-020 | Hosting for a non-technical owner: accepted risk or a decision? | T-036; contest rule 3 | **answered 2026-10-24**: Docker, three commands through `make`; ADR 0022, T-052 |
| Q-021 | "Windows and macOS through Docker Desktop": accepted risk for rule 2? | nothing | **closed 2026-11-03**, restated 2026-11-07: the organisers prefer Docker not be necessary, ADR 0025 was rejected, so the preference is **knowingly unmet** — an accepted risk against rule 2 |
| Q-022 | The plan file named in CLAUDE.md does not exist: drop or restore? | Planner step 2 | **answered 2026-11-03**: dropped; `.claude/agents/planner.md` updated |
| Q-023 | How is a task retired? No transition exists | Q-016, Q-017 | **closed 2026-10-23**: `make retire T=... N="reason"`, a terminal state needing a stated reason |
| Q-024 | Three pre-ADR 0014 manual criteria on done tasks: close or leave? | nothing | **answered 2026-11-03**: leave them |
| Q-025 | Accept ADR 0020 (mutation testing required of the engine, on its own cadence)? | T-041, T-042, T-043 | **closed 2026-10-24**: accepted. T-041 and T-043 unblocked |
| Q-026 | Accept ADR 0021 (when a criterion is manual: people and omissions, not claims about the code)? | nothing (both named blockers were already resolved) | **answered 2026-11-03**: accepted |
| Q-027 | Accept ADR 0022 (Docker is the install path, the owner is technical by self-selection)? | T-052; T-036; amends 0019 | **closed 2026-10-24**: accepted. T-052 readied |
| Q-028 | Reachability: how does the instance get a public HTTPS address? | nothing now | **answered 2026-11-07**: no path is supported or documented; the owner deploys as their own technical skill allows |
| Q-029 | Should ADR 0020 rule 3's sensitive-path list be a governed artefact (an ADR) rather than a tested list in a script? | T-043 criterion 15; any future engine file | **answered 2026-10-25**: (a), the tested list, plus a note in ADR 0020 |
| Q-030 | Accept ADR 0023 (final grace period, two distinct channel types, late cancellation; supersedes 0016)? | T-060 to T-064; supersession of 0016 | **answered 2026-10-26**: accepted. 0023 is `accepted`, 0016 `superseded by 0023`; clause 7.3 then corrected by 0024 |
| Q-031 | A duress signal: a second token that confirms life while freezing or silently activating? | T-065 to T-068; ADR 0023 clause 7 | **answered 2026-10-26**: a PIN that both freezes and alerts a third party; the freeze expires |
| Q-032 | Does unlock accumulate shares across sittings, or stay one sitting (ADR 0015 assumption 3)? | The window late cancellation was reasoned about; T-034 scope; T-062 | **answered 2026-11-27**: (a), one sitting |
| Q-033 | Which channel reaches the duress contact, and does it reuse a configured provider or need its own? | T-067; ADR 0023 clause 7.5 | **answered 2026-10-26**: the owner configures it; option (a), the configured providers of that channel |
| Q-034 | Accept ADR 0024 (nothing comparable is stored in clear, and the owner sets it from the interface)? | T-065, T-069, T-070, T-071; corrects 0023 clause 7.3, amends 0015 | **answered 2026-10-27**: accepted |
| Q-035 | Does the settings area replace hand-edited configuration entirely, and does it extend to the provider credentials? | T-070, T-071, David's settings pages, the install guide | **answered 2026-10-27**: (b), the credentials included |
| Q-036 | Does ADR 0013 get amended in place, or superseded, now that its worktree remedy is proven not to isolate the build cache? | nothing | **answered 2026-11-03**: amended in place, still `accepted` |
| Q-037 | Five unstarted tasks carry the single-rename mutation probe that made T-061 unsatisfiable. Fix them now, or when each is readied? | T-056, T-067, T-069, T-070, T-071 at the moment each is readied | **answered 2026-11-03**: fix each at ready time; all five carry the do-not-ready note |
| Q-038 | Accept ADR 0025 (native binaries primary, Docker supported; macOS on a GitHub Actions runner)? | nothing | **answered 2026-11-07: rejected**; native packaging deferred, may be revisited in January 2027 |
| Q-039 | What comes out of February to pay for native packaging? | nothing | **closed 2026-11-07: moot** — nothing comes out, because the native packaging work does not enter it (Q-038 rejected) |
| Q-053 | No time estimates anywhere: does `estimate_h` come out of the task harness too? | `scripts/tasks.py`, `docs/tasks/SCHEMA.md`, 74 task files, `.claude/agents/planner.md` | **partly answered 2026-11-07**: no estimates in prose, done. Whether the `estimate_h` field is removed is **open** — a harness change nobody has asked for |
| Q-040 | May a DoD criterion assert over documentation prose? | T-063, T-036; ADR 0021; `docs/tasks/README.md`; every future DoD | **answered 2026-11-07: no**, none may. The documentation obligation stays; one human pass before submission |
| Q-041 | Two further criteria read prose: does Q-040 reach them? | T-070 (rustdoc comment), which may not be readied until this is settled. T-029 no longer: its criterion 6 was rewritten to hold under either answer (2026-11-09) | open |
| Q-044 | Accept ADR 0026 (the design artifacts are the visual authority; the design system's tokens are the only source of styling)? | T-086, T-087, T-088, T-089, T-091; the `design` field on T-029, T-034, T-037, T-064, T-067, T-068, T-071 | **answered 2026-11-07**: ADR 0026 accepted; option (b), `pins.json` alone holds the pins, no ADR cross-check, the question-id check stays |
| Q-045 | Fonts: vendor from the upstream releases with their licences, use the artifact's files, or stay on system fonts? | T-092 | **answered**: (a), upstream and unmodified (2026-11-07); the exact repositories, releases and files confirmed 2026-11-08 |
| Q-046 | Publish the brand book and the two canvases in the repository (irrevocably), or keep them in the owner's account? | Nothing; ADR 0026 section 3 defaults to not copying them | **answered 2026-11-07**: the brand book and component pages only, later, after the owner re-reads them; nothing committed now |
| Q-047 | The vault artboards treat documents as write-only with clear titles; ADR 0015 seals titles and lets the owner read. Which holds? | T-029's screens; the document count on T-088's vault rows | **answered 2026-11-07**: ADR 0015 holds |
| Q-048 | May the check-in page show the last check-in date to whoever holds the link? | One line on T-091's page; T-090 leaves the read untouched meanwhile | **answered 2026-11-07**: not shown |
| Q-049 | Five states no artboard draws (final grace, duress freeze, check-in code field, settings pages, the heirs' view after a cancellation): draw them, or build them in the design system's vocabulary? | Nothing; T-064, T-067, T-068, T-034 proceed on the second reading | **answered 2026-11-07**: (c), build now, redraw later if disliked |
| Q-050 | Which Spanish register do the heir pages use? | T-034's Spanish copy | **answered 2026-11-07**: "ustedes" |
| Q-051 | One confirmation on the secrets screen, as drawn, instead of a tick beside every secret as built? | T-089 criterion 5 | **answered 2026-11-07**: one checkbox |
| Q-052 | May a throttled login answer distinctly (429, with the limit and the window), instead of the same 401 as a wrong password? | T-093 criteria 12 and 19, and its readiness | **answered 2026-11-08**: option (a), a throttled login answers 429 |
| Q-042 | Spanish quotations in ADRs: an exception to ADR 0010, or teach the check? | `make check` on main, therefore every task's last criterion | **answered 2026-11-07**: teach the check; then **superseded the same day by Q-054**, which removed every quotation, so the exemption was withdrawn |
| Q-043 | How is a no-network test expressed, now Compose v5 removed `--network`? | T-063 criterion 5, and any later no-network guard | **answered 2026-11-07**: preinstall `rustfmt` and `clippy` in `docker/Dockerfile.dev` and use `docker run --network none`. Applied as `make test-offline` |
| Q-054 | Do verbatim quotations of the owner's words belong in the repository at all? | ADRs 0010, 0015, 0016, 0017, 0021, 0023, 0024, 0025; this file; `scripts/check_language.py` | **answered 2026-11-07: no.** The decision and its reasoning are recorded in neutral English; the conversation is not. The quoted-speech exemption is withdrawn |
| Q-055 | Should every task keep its own repo-wide `make check` criterion, or should that gate live once, at verification and merge? | nothing; new tasks keep the criterion meanwhile (T-097 does) | open |
| Q-056 | Accept ADR 0027 (an opened vault does not stay open; a late check-in closes every vault; corrects 0023 clause 5)? | T-062's readiness; clause 5 of ADR 0023 | **answered 2026-11-27**: accepted, option (a) |
| Q-057 | Which form of a share is canonical: the compact JSON the owner hands out, or the core's `ETERNIA-SHARE-1:` line, and where is the other one translated? | nothing; T-098 and T-034 accept both forms meanwhile | **answered 2026-11-27**: (c), JSON canonical and read by the core; T-099 |
| Q-058 | A seven.io sandbox key delivers no message. Is a live key spent once to prove a text actually arrives on a phone? | T-076 proves the client against the live API but cannot prove delivery; nothing is blocked | open |
| Q-059 | An heir with no email is never told the vault is ready. Require an email, warn the owner, or reach them another way? | T-109's readiness; T-108 proceeds under every answer | **answered 2026-11-28**: (a), an email is required for every heir; T-109 ready |
| Q-060 | The unlock page's key field: a full-width single line as the boards draw it, or a box that shows the whole key? | Nothing; T-110 makes the field full width meanwhile | **answered 2026-11-28**: (b), a box that shows the whole key; T-114, after T-110 |
| Q-061 | Does Q-050's 'ustedes' reach the Spanish heir notice, which addresses the heirs as 'vosotros'? | Nothing; T-112 changes only the vault's name | **answered 2026-11-28**: (a), 'ustedes' for the group, 'tú' for the one heir; folded into T-112 |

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
* **Answered 2026-11-27:** **one sitting.** All heirs enter their shares on one
  page and submit them together in one request; the instance never accumulates
  shares across sittings and holds none between requests. The reason is the one
  ADR 0023 section 5 records from 2026-10-26: the opening is an event the
  shareholders, often including a notary, already hold in person, so a single
  sitting costs them nothing, while accumulation would keep recovery material
  on the instance for days for an owner who may be alive. ADR 0015 assumption 3
  is confirmed as written; T-022's input model stands; the unlock is built as
  T-098 (endpoint) and T-034 (page).
* **Status:** **answered 2026-11-27**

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
* **Answered 2026-10-25, for mail only:** **two mail providers at launch --
  Resend and generic SMTP.** More are expected: ADR 0016 already models
  providers as a declared set with an `id` and a `type`, so these two are the
  first implementations of that interface and not a closed list.
* **Correction, 2026-10-25 (planner):** this entry previously recorded the
  answer as "Resend and generic SMTP, SMS not decided" and treated the question
  as answered. **That was wrong twice over.** The owner answered the *mail* half
  of a question whose title covers mail and SMS, and the planner did not flag
  the gap; and the closing clause "SMS is not needed for the MVP" was the
  planner's inference, not part of the decision, and it is now **false**. The
  decision of 2026-10-25 recorded in ADR 0023 makes SMS a heartbeat
  channel and requires every pipeline to name at least two distinct channel
  types, so an SMS step is mandatory to run an instance at all.
* **Still open: which SMS provider.** No implementation and no vendor is
  chosen. Until one exists the two-channel-type minimum can only be satisfied
  with the outbox provider, which delivers nothing, so **a usable MVP for
  10 Feb 2027 now depends on this**. The planner has no recommendation to
  offer: the SMS market was not surveyed and naming a vendor here would be a
  guess.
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
  here"); ADR 0023, `### Open questions` and its `Consequences` (SMS on the
  critical path); T-030 notes.
* **Blocks:** real delivery in the MVP of 10 Feb 2027, and under ADR 0023 the
  ability to run an instance with anything but the outbox. **No task exists yet
  for any real provider**, mail or SMS; T-063 creates the SMS one and is
  deliberately left without a vendor until this is answered.
* **Answered 2026-11-03, the SMS half:** **seven.io.** The question is now
  fully answered: Resend and generic SMTP for mail (2026-10-25), seven.io for
  SMS.
* **What it unblocks:** T-063, which was deliberately written without a vendor,
  is `ready` as of 2026-11-03. With it, an instance can satisfy ADR 0023
  clause 1's two-distinct-channel-types minimum with providers that actually
  deliver, instead of only with the outbox.
* **What seven.io costs, on the same terms recorded for the mail providers:**
  it sees the owner's phone number and the timing of every check-in, so it
  learns when the switch is approaching activation and, for the duress alert
  (ADR 0023 clause 7.5), that a third party was contacted. `README.md` states
  it. **Correction, 2026-11-07:** this entry previously said "T-063 criterion 6
  requires `README.md` to state it". That criterion no longer exists — it was
  removed under Q-040, the standing rule that no DoD criterion asserts
  over documentation prose. The README paragraph itself is still written, and is still in
  T-063's `scope.in`; what is gone is the command that checked it.
* **seven.io has a sandbox environment, recorded 2026-11-07,** for use in a
  later phase. It is **not** for T-063:
  that task's criterion 5 runs the whole server suite with the network
  disabled, and that guard is unchanged. A live sandbox send belongs to a
  later end-to-end delivery task. **No such task exists yet, deliberately:**
  it cannot run until the owner creates the seven.io account and supplies an
  API key, so it would enter the board already blocked on them, and the shape
  of what it would test depends on what T-063 actually builds. It is recorded
  here and in T-063's notes so whoever plans that phase finds it.
* **Status:** **answered** (mail 2026-10-25, SMS 2026-11-03)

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
* **Blocks:** nothing on the board any more -- see the correction below.
* **Correction, 2026-11-03 (planner):** the premise of this entry is out of
  date and was still being relayed as current. **Neither task is in `review`.**
  Both were **retired on 2026-10-24** by the owner, with a stated reason in
  each task's log: "Withdrawn by the web direction, not failed... keep it as a
  record of what was designed, and write the user guide fresh once the frontend
  exists." `docs/tasks/retired/T-019.json` and `docs/tasks/retired/T-020.json`.
  That is substantively the first option this entry recommended, taken through
  the `retired` state Q-023 created rather than through `pass`.
* **Why it is still open:** both were accepted on 2026-11-03, and **it is not
  clear what that means now that both are already retired.** Read literally it would pass documents describing the superseded
  offline design (ADR 0007, no trusted operator), which ADR 0018 withdrew --
  leaving the repository contradicting its own December submission. The
  planner will not act on either reading. **The owner's intent is being
  confirmed**, and the two readings are: (a) they stand retired as the record
  of a withdrawn design, and a fresh rewrite task is opened against the current
  design before publication; or (b) something else they meant by "Aceptadas".
  **Nothing was changed on either task.**
* **Status:** **open** -- awaiting the owner's clarification of "Aceptadas",
  2026-11-03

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
* **Answered 2026-11-03:** **no.** The repository stays private. Nothing else
  changes: the publication boundary T-005 settled on 2026-09-10 ("100% open
  source, nothing reserved, publication deferred") is untouched, no task moved,
  and `CLAUDE.md`'s standing statement that the repository is not public yet
  remains correct. Contest rule 1 is a 10 Feb 2027 obligation, not a today one,
  and ADR 0001 makes publication irreversible, so deferring costs nothing and
  reverses nothing.
* **What is still true and still owed:** ADR 0018 says the project must stop
  claiming "nobody can read your secrets" before it is published. That is
  T-035's work and it is not done. Publication must not happen before it.
* **Blocks:** making the repository public -- deliberately, for now.
* **Status:** **answered 2026-11-03: no**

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
* **Answer (2026-10-24):** the install path is a Docker image, built and
  started through `make`, in three commands simple enough for a non-technical
  person to run. Every portability and deployment problem is answered with
  Docker.

  Docker Desktop being itself a barrier was raised and accepted: the audience
  for a tool of this kind is assumed to have a minimum of technical knowledge,
  and the install path is not designed for someone with none.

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
* **Closed 2026-11-03 by the organisers' own answer.** The owner took the
  recommended option and asked them how they read rule 2. **They answered that
  it is preferable that Docker not be necessary.** That is not "accept the
  risk" and it is not a free choice: it is a soft requirement from the body
  that judges the entry, so native binaries move from a contingency to work the
  project owes.
* **What follows:** of three options weighed on 2026-11-03, the one taken was
  **building the macOS binary on a GitHub Actions macOS runner**
  rather than on their own Mac (option B, which breaks ADR 0003's purpose and
  loses third-party reproducibility) or shipping macOS through Docker only
  (option C, which answers the organisers with "two out of three").
* **Recorded in:** **ADR 0025** (`proposed`), which amends ADR 0003, ADR 0019
  and ADR 0022; ADR 0019's `### How rule 2 is met` now carries a supersession
  note, and the 2026-10-19 decision recorded inside it is marked superseded;
  ADR 0022's `### How rule 2 is met by one image` carries an amendment note.
* **Blocks:** nothing further. It is replaced by Q-038 (accept ADR 0025) and
  Q-039 (what February loses to pay for it).
* **Status:** **closed 2026-11-03**: the organisers prefer Docker not be
  necessary; ADR 0025 is the response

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
* **Answered 2026-11-03:** **drop the reference**, the recommended option.
* **Applied the same day:** `.claude/agents/planner.md` step 2 now reads the
  ADRs and the board instead of a plan file. **CLAUDE.md needed no change**:
  the reference this entry attributed to its opening section is no longer
  there, having gone in the 2026-10-18 rewrite. `grep -rn "plans/" CLAUDE.md
  .claude/` now returns nothing.
* **Recorded in:** `.claude/agents/planner.md`, `## Before writing anything`,
  item 2.
* **Blocks:** nothing.
* **Status:** **answered 2026-11-03: dropped**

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
* **Answered 2026-11-03:** **OK to the recommendation -- leave them.** The
  three criteria stay as the verifier closed them, the three
  `make validate-tasks` warnings stay, and no `done` task is edited. A rule
  made later does not retroactively invalidate work that was verified with
  evidence at the time, and the warnings are the honest record that those three
  were closed under the older rule.
* **What makes leaving them safe rather than negligent:** T-048 is `done`, so
  two of the three claims -- T-004 criterion 10 and T-011 criterion 3 -- are now
  proved by `every_entropy_claim_matches_the_constant_behind_it` on every run,
  which is strictly stronger than the one-off reading they were closed on.
  T-007 criterion 5 judges whether a written argument is coherent and stays
  manual by ADR 0021's own rule; it is not re-opened.
* **Recorded in:** `scripts/tasks.py` (`PRE_0014_TASKS`); the three task files
  under `docs/tasks/done/`; `make validate-tasks` warnings.
* **Blocks:** nothing.
* **Status:** **answered 2026-11-03: leave them**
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
* **Answered 2026-11-03:** **accept**, as written.
* **Applied the same day:** `docs/adr/0021-when-a-criterion-is-manual.md` is
  `accepted` and carries the acceptance line; the index row in
  `docs/adr/README.md` matches and `make check-adr-index` is green.
* **What it unblocks, with a correction:** this entry listed T-048 and T-045
  criterion 4 as blocked. **Both were already resolved before this answer
  arrived** -- T-045 and T-048 are `done`, and the owner closed T-045
  criterion 4 on 2026-10-24 on T-048's evidence. So acceptance unblocks nothing
  on today's board; what it does is make the rule governing rather than
  advisory for every criterion written from now on.
* **Recorded in:** `docs/adr/0021-when-a-criterion-is-manual.md` (status
  `accepted`); index row in `docs/adr/README.md`.
* **Blocks:** nothing.
* **Status:** **answered 2026-11-03: accepted**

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
* **Blocks:** nothing now. It blocked T-036's HTTPS section until 2026-11-07.
* **Answered 2026-11-07: none of them. The project supports and documents no
  specific HTTPS path.** Given that the project ships as a Docker image, where
  the owner runs it is irrelevant to the project, and how much trouble the
  deployment costs falls to the owner's own technical skill. In practice most
  deployments are expected to use certbot with Let's Encrypt, and the rest a
  purchased certificate, so the project documents neither.

  Reachability is therefore the **owner's own deployment problem**, not the
  project's. The planner's recommendation -- pick exactly one path and document
  it end to end -- was not taken.

* **Consequences, accepted rather than open.** These were weighed before the
  decision was confirmed and accepted with it, so they are recorded here as
  accepted costs and not as outstanding risks:
  * The **check-in link must be reachable from the owner's phone away from
    home**, or the dead man's switch cannot be answered from anywhere but the
    owner's own network.
  * **The heirs' unlock page must be reachable from the heirs' own homes.**
    Without a public address there is no inheritance at all, which is the
    product's purpose. This is the heavier of the two.
  * **Eliminatory rule 3 (for non-technical people) and the ease-of-use
    criterion are both touched.** The entry now assumes an owner who can deploy
    a public HTTPS service themselves. That is consistent with ADR 0022's
    "technical by self-selection", and it moves the bar higher than ADR 0022
    set it: that ADR made the owner run three `make` commands, this makes them
    obtain a domain and a certificate unaided.
* **Planner's recommendation, neither accepted nor rejected by the owner, so
  recorded as a recommendation and not a decision:** T-036's install guide
  should state plainly that **a public address with a valid certificate is
  required, and why** -- the check-in link and the heirs' unlock link are
  opened from elsewhere -- even though the project picks no path, naming
  certbot/Let's Encrypt as the common case without supporting it. The reason is
  narrow: T-036's manual criterion asks whether an owner can follow the guide
  alone, and that judgement is only worth taking if the guide is honest about
  what it does not do for them. The planner has folded this into T-036's
  existing scope rather than creating a task; see the note in
  `docs/tasks/backlog/T-036.json`.
* **Status:** **answered 2026-11-07**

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

### Q-030 Accept ADR 0023: a final grace period, two distinct channel types, and late cancellation

* **Question:** Accept ADR 0023 as written, superseding ADR 0016?
* **Options:** accept · amend first (say what) · reject.
  **Recommended: accept.** It records four decisions the owner made on
  2026-10-25; what the ADR adds is the accounting -- that the final grace
  period does not stop a patient attacker, that the two-channel minimum puts an
  SMS provider on the critical path, and that a late cancellation discards
  shares heirs already entered.
* **Why a new ADR and not an edit to 0016:** ADR 0016 is `accepted` and four
  tasks were written against its `Semantics` section. This decision contradicts
  that section's central sentence -- exhausting the last step is no longer
  activation -- so editing 0016 in place would erase what the shipped code was
  built to. Reasoning in ADR 0023, `### Why this supersedes rather than amends`.
* **Recorded in:** `docs/adr/0023-final-grace-period-and-channel-diversity.md`
  (status `proposed`); index row in `docs/adr/README.md`.
* **Blocks:** T-060 to T-064. On acceptance, ADR 0016 becomes
  `superseded by 0023`.
* **Answered 2026-10-26:** the owner **approved ADR 0023**. ADR 0023 is now
  `accepted` and ADR 0016 is `superseded by 0023`, with the index updated.
* **What happened next, the same day:** the owner **overruled clause 7.3** of
  the ADR they had just accepted — the clause storing both PINs in clear — and
  then overruled the first correction's mechanics as well. Both corrections are
  ADR 0024, and clause 7.3 of 0023 carries the amendment in place with the
  reasoning that was wrong kept and marked. Accepting 0023 is therefore
  accepting it **as corrected**; the clause as originally written is not the
  decision.
* **Status:** **answered 2026-10-26**

### Q-031 A duress signal

* **Question:** Should the owner have a second token or password that looks
  like a normal check-in but behaves differently -- freezing the pipeline so it
  never activates, or silently activating it at once?
* **Why it is asked:** it is the **only** mechanism discussed on 2026-10-25
  that acts against the attacker the owner described. A final grace period
  delays a patient kidnapper and nothing more, because the software is public
  and the duration is the owner's own configuration. A duress signal is the one
  idea that changes the outcome rather than the timing.
* **Options:** (a) no duress signal · (b) a freeze token -- the pipeline stops
  and the dashboard shows why, so an attacker watching sees a normal check-in ·
  (c) a silent-activation token -- it reports success to the attacker while
  firing the switch · (d) decide later, after the MVP.
  **Recommended: (d) for now.** Each of (b) and (c) needs a second secret the
  owner recalls correctly under duress, and each has a bad accident mode: (b)
  is a switch that never fires, (c) is an activation nobody meant. Neither
  belongs in the 10 Feb 2027 MVP ahead of the things that are eliminatory.
* **Answered 2026-10-26: (a) and (c) together.** The duress signal **freezes
  the pipeline and alerts a third party**. Silent activation was rejected. An
  earlier reading of the answer as (c) alone was corrected once it was clear
  that freezing had not been agreed separately.

  The freeze **expires**: it holds for a configured duration and the pipeline
  then resumes, rather than holding forever, so a switch cannot be disabled
  permanently by one duress signal.

  The third-party contact is alerted so that they can **act outside the
  system** — raise the alarm elsewhere. They get no power inside Eternia: no
  unfreeze, no extension, no view of the vaults, and they are told **only** on
  a duress signal, never on routine notices.

  The signal is a **PIN entered on the check-in link's confirmation page**, not
  a second link in the notice, so the notice itself carries no evidence that a
  duress path exists.

* **Recorded in:** ADR 0023, `### 7. A duress signal: a PIN that both freezes
  the pipeline and alerts a third party`. The *not adopted* section now carries
  only the branches that were rejected (silent activation, two links, a
  third-party lever, a freeze with no expiry).
* **Blocks:** T-065, T-066, T-067, T-068. Still gated on Q-030 (accepting
  ADR 0023 as a whole) and, for the contact's delivery, on Q-033.
* **Status:** **answered 2026-10-26**

### Q-032 Does unlock accumulate shares across sittings?

* **Question:** When the owner approved late cancellation they described
  opening as a process: *"heirs receive links and enter shares over days, and
  the vault opens when the k-th share arrives"*, so that a cancellation can
  find shares the instance has already seen. **The current design does not work
  that way.** ADR 0015 assumption 3 says heirs unlock in **one sitting** -- all
  shares on one page, submitted together -- and T-034's `scope.out` excludes
  "entering shares from separate devices over time" for that reason. Under
  ADR 0015 the instance never holds a partial set, so the exposure window the
  owner accepted does not exist.
* **Why the planner did not resolve it:** this is ADR 0015's question, not
  ADR 0023's, and it is already open with the owner as Q-008. Choosing here
  would settle an accepted ADR's assumption inside an unrelated decision.
* **Options:** (a) **unlock stays one sitting** -- ADR 0015 and T-034 are
  unchanged, late cancellation is still worth having but covers only the days
  between the heirs being notified and any of them acting, and no share is ever
  held between requests · (b) **unlock accumulates** -- the instance holds
  shares until k arrive, which is what the owner pictured, and ADR 0015
  assumption 3 and T-034 both have to change · (c) decide with Q-008.
  **Recommended: (c), and if forced to choose now, (a).** Accumulation means
  the instance stores recovery material for a vault that has not opened, for
  days, for an owner who may still be alive. That is a materially worse
  exposure than anything the one-sitting model carries, and it should be
  adopted deliberately for a usability reason, not inherited as a side effect
  of a cancellation rule.
* **What ADR 0023 does in the meantime:** it states the rule for both cases --
  **no share the instance is holding for an incomplete unlock survives a
  cancellation** -- and records plainly that under (a) there is nothing to
  discard. T-062 is written so its criteria hold under (a) and do not presume
  (b).
* **Recorded in:** ADR 0023, section 5,
  `#### The owner's premise and ADR 0015 disagree`; ADR 0015 assumption 3;
  T-034 `scope.out`.
* **Blocks:** nothing immediately. It decides whether T-034 and ADR 0015 need
  rewriting, and whether T-062 gains a criterion about held shares.
* **Answered 2026-11-27:** **(a), unlock stays one sitting**, decided together
  with Q-008. Shares are submitted together in one request and never held
  between requests, so ADR 0015 and the unlock tasks (T-098, T-034) keep the
  one-sitting model, late cancellation covers the days between the heirs being
  notified and their sitting, and T-062 criterion 6 keeps its present form: no
  share is held after a cancellation because none is ever held between
  requests. The accumulation branch of ADR 0023 section 5 stays recorded only
  as what would have to be built if this is ever revisited.
* **Status:** **answered 2026-11-27**

### Q-033 Which channel reaches the duress contact

* **Question:** ADR 0023 clause 7.5 decides the duress contact is alerted only
  when the signal is used, and gets no power inside Eternia. It does **not**
  decide *how* the alert reaches them. Is the contact a mail address, a phone
  number, or either; and is the alert sent through the providers already
  declared for the check-in pipeline, or through a provider of its own?
* **Why it is asked:** the pipeline's providers exist to reach the **owner**.
  Reusing them for the contact means a mail account the attacker may have
  compromised is also the one that alerts the person meant to raise the alarm.
  Giving the alert its own provider is one more credential in the
  configuration, which is one more thing an owner has to set up correctly for a
  path that fires once in a lifetime or never.
* **Options:** (a) one contact address, alerted through every configured
  provider of the matching channel, exactly as clause 3's final-grace notice
  goes out · (b) one contact with its own dedicated provider, independent of
  the check-in pipeline · (c) several contacts, any channel, all alerted.
  **Recommended: (a)**, because it needs no new provider machinery and clause 3
  already establishes the fan-out, and because the attack where the owner's
  mail provider is compromised is answered better by the contact being a
  *different address* than by the message taking a different route.
* **Answered 2026-10-26: the owner of the vault and of the dead man's switch
  configures it.** So the contact and the channel that reaches them are **the owner's
  configuration**, set from the instance's settings page (ADR 0024), and not a
  provider interface of their own. That is option **(a)**: one contact, with the
  channel it belongs to, alerted through the configured providers of that
  channel exactly as clause 3's final-grace notice fans out. No new provider
  machinery.
* **Recorded in:** ADR 0023 clause 7.5 (rewritten with the answer); ADR 0024
  clause 2, which lists the duress contact among what the settings area sets;
  this entry.
* **Blocks:** T-067, which implements the alert. T-065 and T-066 do not depend
  on it. T-065 stores the contact and rejects its absence, which the answer does
  not change.
* **Status:** **answered 2026-10-26**

### Q-034 Accept ADR 0024: nothing comparable is stored in clear, and the owner sets it from the interface

* **Question:** Accept ADR 0024 as written? It is the planner's working-out of
  two corrections the owner already made, so the substance is theirs; what needs
  confirming is the mechanics and where the cost lands.
* **What the owner already decided**, and what is therefore not in question:
  nothing comparable is stored in clear, and the owner configures it from the
  interface rather than from a command.
* **What the ADR adds, and what acceptance is really about:**
  * **`ownerPassword` moves too**, which the owner's "the PIN or the password"
    asked for, recorded in a new ADR rather than inside 0023 or by editing the
    accepted 0015. Reasoning in ADR 0024 clause 4.
  * **The hash is persisted in the data directory, not in the configuration
    file**, because the instance writes one and the owner writes the other, and
    a programmatic rewrite of a hand-edited TOML destroys its comments and
    races its edits. So settings now live in **two files** and the install guide
    has to say which is which. ADR 0024 clause 3.
  * **One plaintext survives, deliberately: the initial `ownerPassword`.** There
    is no first login without it. The instance hashes it on first start and
    warns on every start until the owner deletes the field. A backup taken
    during setup therefore still contains the install password. This is the
    single remaining instance of the leak the decision closes, and it is bounded
    to a credential the owner is told to change.
  * **Neither PIN ever accepts a plaintext from the file**, at any time: an
    instance that finds one refuses to start.
  * **A measured cost:** each Argon2id verification is about 64 MiB and tens of
    milliseconds, and clause 7.2's indistinguishability requires **two** per
    check-in attempt, about 128 MiB. Unless the throttle admits a request before
    any hash is computed, the check-in route is a memory-amplification denial of
    service — and a stalled instance sends nothing, which is a path toward
    activation. Whether the existing throttle's bounds suffice is **measured by
    T-069, not assumed.**
* **What it costs the owner:** at install, nothing they would not already do —
  they set a password on a page. What it takes away is the ability to read a
  forgotten PIN out of their own file; what it gives back is changing it in
  thirty seconds from a page.
* **What it does not fix, stated so nobody later believes it did:** a reader of
  the configuration or the settings file still learns **that** a duress PIN is
  configured, only not what it is. Hiding its existence is a different problem
  and this does not solve it.
* **Options:** accept · amend first (say what) · reject.
  **Recommended: accept.**
* **Recorded in:** `docs/adr/0024-comparable-secrets-are-hashed.md` (status
  `proposed`); index row in `docs/adr/README.md`; clause 7.3 and 7.5 of
  ADR 0023, amended in place.
* **Answered 2026-10-27: accepted.** The owner read a summary of the ADR in
  conversation -- the replayed/compared distinction, what hashing buys, the
  three costs (the install password staying in the file until deleted, ~64 MiB
  per verification twice per attempt, and settings split across two files), and
  what it does not fix -- and accepted it as written.
* **Blocks:** nothing now. T-065 (rewritten against it), T-069, T-070 and T-071
  may be readied, and David's settings pages are noted in
  `docs/notes/for-david-web-decisions.md`.
* **Status:** **closed 2026-10-27** -- accepted

### Q-035 How far does the settings area go, and does it reach the provider credentials?

* **Question:** everything the owner's plan consists of has to be configurable
  from the interface. ADR 0024 takes the wide reading: the login password, both PINs,
  the duress contact and channel, `finalGracePeriod`, `duressFreezePeriod` and
  the check-in pipeline itself. Two things that reading leaves undecided:
  1. **Do the provider credentials move to the interface too?** They are
     replayable, so they are stored in clear whatever page sets them, and a form
     that collects them is a form holding a replayable secret. The interface
     would be more usable; nothing is gained at rest.
  2. **Does the configuration file keep anything the interface cannot set?**
     ADR 0024 leaves it the data directory, the public address and the language
     — settings that are properties of the deployment rather than of the owner's
     plan. Whether even those should be editable from a page is a question about
     whether the instance can safely change a path it is running on.
* **Why it is asked rather than decided:** it is the difference between a
  settings area and a full administration interface, which is a materially
  larger piece of work on David's side, on the critical path to 10 Feb 2027
  beside the SMS provider.
* **Options:** (a) ADR 0024's scope as written — the owner's plan is in the
  interface, the deployment is in the file, credentials stay in the file ·
  (b) (a) plus the provider credentials · (c) everything in the interface,
  including the deployment settings, and the configuration file reduced to a
  pointer at the data directory.
  **Recommended: (b).** The credentials are the most error-prone thing an owner
  pastes and the one a page can validate by sending a test message, which is
  worth more to contest rule 3 than keeping them out of a form buys. (c) means
  an instance that can change the path it is reading its own state from, which
  is a failure mode with no good recovery.
* **Answered 2026-10-27: (b)** -- the owner's whole plan in the interface, the
  provider credentials included.

  The aim set is wider than (b): the platform must be **fully configurable,
  simply, by a non-technical user**. Read literally that is (c). (c) carries
  one failure with no recovery -- a page that can change `dataDirectory` can
  leave the instance reading state from somewhere its state is not, and fixing
  that needs the login, which needs the state -- so the decision settled on (b)
  with the deployment settings left in the file.

  So the file keeps exactly three fields -- `dataDirectory`, `publicBaseUrl`,
  `language` -- and every one of them is a property of **where the instance
  runs**, not of what the owner wants it to do. Nothing about a vault, a
  schedule, a channel, a contact or a secret is in a file any more. The install
  guide has to be honest that a first run still touches one, and the gap to
  full configurability is those three lines.
* **Recorded in:** ADR 0024, `### 2. The owner sets them from a page in the
  instance`, where the narrower reading's one stated reason is the credentials;
  this entry; `docs/notes/for-david-web-decisions.md`.
* **Blocks:** nothing. It decides how many settings endpoints T-070 and T-071
  cover and how many pages David builds; both grow by the provider credentials.
* **Status:** **closed 2026-10-27** -- (b)
* **Applied to T-071 on 2026-11-07, eleven days late.** This answer was
  recorded here and in ADR 0024 and **never reached the task that implements
  it**. `docs/tasks/backlog/T-071.json` was written on 2026-10-26, the day
  before the answer, and its `scope.out` deferred the provider credentials to
  this question; `scope.in` listed only the PINs, the password, the duress
  contact and the two periods. As it stood, T-071 could have been implemented
  in full and the owner would still have been hand-editing the seven.io API
  key into `deploy/eternia.toml` — the exact failure the owner's instruction
  was about. Now fixed: `scope.in` carries the provider credentials, `scope.out`
  keeps only the deployment settings this answer deliberately left in the file,
  and three criteria cover the new surface. **The credentials are not treated
  like the hashed secrets**: they are replayable, so they are stored in clear,
  never hashed, never echoed back by the GET and never logged, and the task
  says so rather than implying a uniform treatment. **T-070 was checked for the
  same disconnect and does not have it** — it covers hashing the login password
  and the first-start bootstrap, which this answer does not touch. Pipeline
  *step* editing and validating a credential by sending a live test message
  remain deferred to their own tasks.

### Q-036 Does ADR 0013 get amended in place, or superseded?

* **Question:** ADR 0013 (`accepted`) says that giving each agent its own
  worktree means each 'gets its own `target/`, its own task board and its own
  temporary files, so no run can be corrupted by another'. The first clause is
  false, and was false when it was written. `docker-compose.yml` pins
  `name: eternia`, so every worktree resolves to the same Compose project and
  mounts the same `eternia_target-cache` volume at `/work/target`. Proven on
  2026-10-30 by writing a marker into `/work/target` from a worktree's
  container and reading it back from the main tree's container. The ADR's
  remedy is weaker than the ADR implies, and CLAUDE.md's rule 'mutate in a
  scratch worktree, never a shared one' rests on it.
* **Why it is asked rather than decided:** amending an `accepted` ADR is the
  owner's call, and the choice between amending 0013 in place and superseding
  it is a judgement about how the decision record reads, not a technical one.
  The substance is the same either way.
* **What the amendment should say**, whichever form it takes: that a git
  worktree isolates the filesystem and the task board but **not** the
  container build cache, which is isolated only by the Compose project name;
  that a shared `target/` can make a verification report success for code that
  would fail if rebuilt, which is how a mutation probe stops proving anything
  while still printing a pass; and that the per-worktree cache moves out of an
  agent's discretion into the Confirmation section as something a command
  checks. That last point strengthens the ADR: it currently states that its
  rule is 'reviewable, not enforceable by command', and after T-073 one half
  of it is enforceable.
* **Options:** (a) amend 0013 in place, keeping it `accepted`, adding the
  cache caveat and the new Confirmation command · (b) write a new ADR
  superseding 0013 · (c) leave 0013 as it is and let T-073's code carry the
  correction alone.
  **Recommended: (a).** The decision itself -- one writer per tree -- is
  unchanged and still right; what was wrong is a factual claim about what a
  worktree isolates and a remedy that was weaker than stated. That is a
  correction to an ADR that stands, which is what an amendment is for, and
  0024 set the precedent here by correcting 0023's clause 7.3 rather than
  superseding it. (c) is rejected: the false clause would stay in an
  `accepted` ADR, and CLAUDE.md's mutation rule would keep pointing at it.
* **Recorded in:** this entry; T-073's `notes`, which states the amendment in
  full and deliberately does not write it.
* **Answered 2026-11-03:** **OK to the recommendation -- option (a), amend
  ADR 0013 in place and keep it `accepted`.**
* **Applied the same day** in `docs/adr/0013-parallel-agents-need-isolation.md`:
  the false Consequences bullet is corrected rather than deleted (it now says
  what a worktree does *not* isolate and points at the amendment); a new
  `### Amendment, 2026-11-03` section states that a worktree isolates the
  checkout and the task board but **not** the container build cache, which is
  isolated only by the Compose project name, names the 2026-10-30 proof, and
  explains that a shared `target/` can make a verification report success for
  code that would fail if rebuilt; and the Confirmation section no longer says
  the rule is unenforceable by command, because after T-073 the per-worktree
  cache is checked by one. The index row in `docs/adr/README.md` records the
  amendment and the status stays `accepted`.
* **Blocks:** nothing. T-073 was executable exactly as written whichever option
  was chosen -- it changes no ADR, and it did not change.
* **Status:** **answered 2026-11-03: amended in place, still `accepted`**

### Q-037 Five more tasks carry the mutation probe that made T-061 unsatisfiable

* **Question:** T-061 was blocked because its criterion 11 renamed the first
  textual occurrence of an identifier (`final_grace_since`) in a Rust file and
  then required the test to fail *with its own assertion, not a compile error*.
  The first occurrence of a field name is necessarily its declaration, so Rust
  severs every remaining use and the probe always dies on a compile error.
  No shape of the code satisfies it. Fixed in T-061 on 2026-10-30, and in
  T-066, which carried the identical probe on `duress_since`.
  A scan of every task found **five more** with the same pattern and the same
  "not with a compile error" wording, all against Rust or Python files that do
  not exist yet:
  * **T-056** criterion 2 — `MODULE_STRINGS` in `scripts/test_tasks.py`
  * **T-067** criterion 14 — `duress` in `crates/server/src/check_in.rs`
  * **T-069** criterion 7 — `allows_attempt` in `crates/server/src/check_in_routes.rs`
  * **T-070** criterion 7 — `stored_password_hash` in `crates/server/src/router.rs`
  * **T-071** criteria 8 and 9 — `is_set` and `validate` in `crates/server/src/settings_routes.rs`

  Each fails whenever the first occurrence of its identifier is a declaration.
  For T-056 the target is Python, where renaming a binding is not a compile
  error, so that one may survive — but it would then rename only the
  definition and leave the uses raising `NameError` at runtime, which is a
  crash rather than the assertion its `check` demands, and its `check` already
  says "by assertion rather than by crashing". T-067's `duress` is the worst
  of the set: it is a bare substring that could first appear in a comment, an
  import or a field name, and the task cannot know which.
* **Why it is asked rather than decided:** the fix for each is the same in
  kind as T-061's — key the mutation on *behaviour* (zero a span, force a
  branch, drop a guard) rather than on an identifier's spelling. But the code
  these five probe **does not exist yet**, so writing the replacement means
  choosing an expression in code nobody has written. T-061 could be fixed
  confidently because its implementation was already committed and the probe
  could be run against it. Doing the same for five unwritten files is
  guesswork, and a probe that names an expression the implementer then spells
  differently fails at the `assert m != s` guard — loudly, which is correct,
  but it blocks the task on its first run.
* **Options:** (a) rewrite all five now, keying each on the behaviour its
  `check` describes, and accept that the named expressions are specified by
  the task rather than observed — with the explicit rule, as T-065's notes
  already carry, that an implementer who spells it differently blocks the task
  rather than repointing the probe · (b) leave them and fix each as part of
  readying that task, when the surrounding code is decided · (c) fix them now
  but only to the extent of replacing the single-rename with a
  behaviour-keyed mutation where the task already pins the expression, and
  flag the rest.
  **Recommended: (b).** None of the five is in `ready`; none blocks anything
  today. The planner readies each one anyway, and at that moment the
  dependency's code exists and the probe can be written against something
  real and *run* before hand-over — which is the step that would have caught
  T-061's defect before it cost an implementation cycle. (a) spends the
  guesswork now and still has to be re-checked at ready time. What makes (b)
  safe rather than negligent is the note added to each of the five tasks in
  this change, so the defect cannot be forgotten.
* **Recorded in:** this entry, and a `notes` line on each of T-056, T-067,
  T-069, T-070 and T-071 naming the criterion and the defect.
* **Answered 2026-11-03:** **OK to the recommendation -- option (b), fix each
  one when it is readied, not now.**
* **Verified the same day:** all five tasks carry the note, and each one names
  its own criterion, states the defect, and ends with **"DO NOT READY THIS TASK
  until that criterion is rewritten to key on behaviour rather than on a name,
  and the replacement is run against real code first. See T-061's fix for the
  shape of the correction."** All five are in `backlog`; none is `ready`. The
  planner that readies each of them owns the rewrite, and the replacement probe
  must be **run** against the dependency's committed code before hand-over --
  that run is the step that would have caught T-061's defect before it cost an
  implementation cycle.
* **Blocks:** nothing now. It blocks T-056, T-067, T-069, T-070 and T-071 at
  the moment each is readied, and the note on each says so.
* **Status:** **answered 2026-11-03: fix each at ready time**

### Q-038 Accept ADR 0025: native binaries as the primary distribution path

* **Question:** Accept ADR 0025? It makes native binaries per platform the
  primary distribution path and keeps the container as a supported second one,
  with the macOS binary built on a GitHub Actions macOS runner. The owner has
  already chosen that runner over their own Mac and over Docker-only-macOS
  (2026-11-03); what this question asks is acceptance of the ADR **with its
  stated price**, which is the part worth their judgement.
* **Why it is asked rather than assumed settled:** the decision is the owner's
  and is recorded, but accepting the ADR commits to three things the choice of
  build host did not by itself: **3-4 weeks of work February does not have**,
  **CI built from nothing** (`.github/workflows/` does not exist; `make ci` and
  `make pr-status` query GitHub but nothing has ever run there), and a
  **weaker reproducibility claim in the short term** -- `make verify-repro`
  builds twice on the same machine, which proves local determinism, not that a
  third party's binary matches the owner's, and with a macOS runner nobody in
  the project pins, that gap stops being theoretical.
* **What the ADR commits to beyond compiling**, because this is where
  ease-of-use is actually at stake and the container was giving it away free:
  auto-start and restart survival in three implementations (systemd, a Windows
  service, launchd -- a dead man's switch that does not come back after a power
  cut is not a switch); HTTPS without a reverse proxy, which depends on Q-028;
  and an installer per platform, since a non-technical person does not untar an
  archive. Unsigned macOS and Windows installers warn on first run, and no
  decision has been taken on paid signing certificates.
* **Options:** accept · amend first (say what) · reject and keep ADR 0019's
  container-only answer. **Recommended: accept.** The organisers stated a
  preference and rule 2 is eliminatory; defending a reading of it against the
  body that wrote it is a worse bet than paying for native binaries.
* **Recorded in:** `docs/adr/0025-native-binaries-as-the-primary-distribution.md`
  (status `proposed`); index row in `docs/adr/README.md`; amendment notes in
  ADR 0003, ADR 0019 and ADR 0022.
* **Blocks:** nothing. No implementation task for native packaging was ever
  created, so the rejection cancels no work in flight.
* **Answered 2026-11-07: rejected**, together with Q-039 and ADR 0025. Native
  packaging is **deferred**, and may be **revisited in January 2027** if it
  proves necessary. The working rule it rests on, set the same day: native
  packaging is a **final task**, and Docker carries the project until then.

* **What the rejection costs, recorded explicitly because it is a risk the
  project now carries on purpose:** the organisers said on 2026-11-03 that it
  is **preferable that Docker not be necessary**, and Docker remains necessary.
  That preference is **knowingly unmet**. It is an **accepted risk against
  eliminatory rule 2**, not an open question, and it is not re-asked here --
  it was decided with the organisers' answer in front of the decider.
* **Where it landed:** ADR 0025 is `rejected` and kept in place with its
  reasoning intact, with its invented time estimates removed (Q-053); its
  amendments to
  `docs/adr/0003-everything-in-containers.md`,
  `docs/adr/0019-rust-server-with-embedded-web-frontend.md` and
  `docs/adr/0022-docker-as-the-install-path.md` are **withdrawn in those
  files**, so no `accepted` ADR cites a `rejected` one as its authority.
  **ADR 0019 and ADR 0022 are the operative answer to rule 2 again.**
  `docs/adr/README.md` and `CLAUDE.md` updated.
* **Status:** **answered 2026-11-07: rejected**

### Q-039 What comes out of February to pay for native packaging

* **Question:** ADR 0025 costs an estimated 3-4 weeks at the ~8-12 h/week
  budget, and February's list was full before it. What is cut?
* **Why it is the owner's and not the planner's:** cutting a feature removes a
  property from the entry, and privacy impact is the heaviest-weighted
  criterion. That is a product decision.
* **The planner's suggestion, offered on 2026-11-03 and explicitly not a
  decision:** the **duress-PIN block, T-065 to T-068, roughly 23 h**, on the
  grounds that no jury reaches a duress feature if the installation fails
  first. **Against it:** the duress design is the owner's own (Q-031,
  2026-10-26) and is written into ADR 0023 clause 7 and ADR 0024, so cutting it
  withdraws an accepted decision and removes a privacy property. T-069 and
  T-070 depend on T-065, and T-070 (hashing the owner's password) is worth
  keeping whatever happens to the duress feature -- so "cut the duress block"
  is not a clean four-task deletion and the planner would have to re-cut the
  dependency.
* **Options:** cut the duress block · cut something else (say what) · accept
  that something slips past 10 Feb 2027 · reject ADR 0025 instead and keep the
  container-only answer (Q-038).
* **Recorded in:** this entry; ADR 0025,
  `### What should come out is the owner's call, not this ADR's`.
* **Blocks:** nothing.
* **Closed 2026-11-07: moot.** The last option was taken: Q-038, Q-039 and
  ADR 0025 are all rejected, to be reconsidered in January 2027 if it proves
  necessary. **Nothing comes out of February, because the native packaging work does not
  enter it.** The duress block (T-065 to T-068), named here as the planner's
  cut candidate, is **not cut**: there is nothing to pay for. If native
  packaging is re-opened in January 2027 this question comes back with it, as a
  new id.
* **Status:** **closed 2026-11-07: moot**

### Q-053 No time estimates: does the `estimate_h` field come out as well?

* **Id:** first recorded as Q-044, which collided with the ADR 0026 questions;
  commit messages may cite the old id.
* **The answered part, 2026-11-07: time estimates are not needed and are not
  written.** No agent writes time estimates in prose any more. They were **invented rather
  than measured**, and presented beside verified facts as though they were
  data -- ADR 0025 carried "3-4 weeks" in four places and "roughly 23 h" for
  the duress block, none of it derived from anything. Those are **removed from
  ADR 0025's text on 2026-11-07**, even though that ADR is now `rejected`,
  because the text stays in the record and will be re-read if native packaging
  is re-opened in January 2027.

* **The open part, and why it is asked rather than assumed.** The estimate also
  lives in the **task harness**, which is a different thing from prose and was
  not covered by the decision. It was **deliberately left untouched** in
  the 2026-11-07 change: it is a harness decision of its own.
  * `estimate_h` is an **optional** field in `docs/tasks/SCHEMA.md`
    ("Estimated hours. The real budget is ~8-12 h/week"), and it is present in
    **all 74 task files**, including `done` and `retired` ones.
  * `scripts/tasks.py:243` prints it on every board line as `~Nh`. Nothing else
    in the harness reads it: it is **not validated, not required, and no
    transition or check depends on it**.
  * `.claude/agents/planner.md` uses hours for **sizing**, not for estimating a
    schedule: "if you estimate more than ~8 h, split it". That is a rule about
    cutting a task down, and removing the field does not remove the rule.
* **Options:** (a) leave it, and simply stop reporting estimates ·
  (b) stop `make board` printing it, keep the field and the history · (c)
  remove it from the schema, the board and all 74 task files. **Recommended:
  (b).** It removes what the decision is against -- a made-up number shown
  as data on every line of the board -- for a one-line change, and keeps the
  append-only record of what past tasks claimed. (c) rewrites 74 files
  including terminal ones, which contradicts the project's habit of not
  rewriting history, for no gain the decision requires.
* **Blocks:** nothing. The board works either way.
* **Status:** **partly answered 2026-11-07** (prose: no estimates). The harness
  question is **open**.

### Q-040 May a DoD criterion assert over documentation prose?

* **Question:** May a task's Definition of Done carry a criterion whose command
  reads a document — a `.md` file, a README paragraph, a doc comment — and
  asserts over its words?
* **Answered 2026-11-07, as a standing rule: tests must not test the
  documentation.** The documentation is live during development and is kept
  updated continuously; it is reviewed thoroughly in one human pass before
  submission, and nothing verifies it by command before then. T-063's README
  criterion is removed under this rule, while the README paragraph it covered
  stays and is written as part of the work.
* **What it means:** **no DoD criterion may assert over documentation prose** —
  no grep, no test that opens a document and inspects its words, no pinned
  literal sentence. The **documentation obligation stays**: documents are live
  during development and updated continuously as part of the work that changes
  what they describe, so a documentation duty belongs in a task's `scope.in`
  and never in its `dod`. One thorough human documentation pass happens before
  submission, ahead of 10 Feb 2027.
* **Why, recorded because the rule outlives the conversation:** a test over
  prose can only show that certain words appear, never that what they say is
  true. This project already paid for that — a comment claimed 160 bits of
  entropy while the code produced 100, and a verifier read the line, said it
  had derived the figure, and passed it. A check pinning that sentence as a
  literal would have passed too, certifying a false claim as *present* rather
  than as *right*.
* **What it does not touch:** a *person* who reads prose. Where a document must
  be judged, the judgement is manual and the owner's (ADR 0014, ADR 0021).
  T-036's criterion asking the owner to follow `docs/install.md` on a clean
  machine is untouched and is the reference example.
* **Recorded in:** ADR 0021, `## Amendment, 2026-11-07: no criterion asserts
  over documentation prose` (which also withdraws that ADR's own row making a
  required caveat in a doc comment automated); `docs/tasks/README.md`, which
  carried the superseded lesson about pinning literal sentences and now records
  that prose is not verified by command at all.
* **Applied in:** T-063 (criterion removed, README obligation kept in
  `scope.in`), T-036 (criterion removed, manual criterion kept).
* **Status:** **answered 2026-11-07**

### Q-041 Two further criteria read prose: does Q-040 reach them?

* **Question:** Q-040 removed the two criteria the owner named. A survey of
  every unfinished task found two more that read prose. Does the standing rule
  reach them, and how?
* **The two:**
  1. **T-070 criterion 6** — a test pinning as literals the sentences in
     `config.rs`'s module documentation that justify storing the owner's
     password in clear, so their return fails. It reads a rustdoc comment, so
     Q-040's letter covers it. But what it guards is a security justification
     ADR 0024 records as **wrong**, so deleting the check without replacing it
     drops a real guard. **Planner's recommendation: rewrite it to execute the
     property** — that the login verifies against an Argon2id hash — and move
     the comment's removal to `scope.in`. That satisfies Q-040 and ADR 0021
     together: a claim about the code is proved by the code, never by the
     sentence describing it.
  2. **T-029 criterion 6** — a frontend test that the destroy dialog states a
     lost destruction key cannot be recovered and that backups of the data
     directory are not reached. This is **UI copy, not a project document**,
     and the boundary is genuinely unclear: contest rule 3 is judged on exactly
     this wording, so a test that the warning is on screen reads more like a
     behaviour check than a documentation check. **The planner does not have a
     recommendation**; it is the owner's call whether Q-040 reaches the
     interface. T-029's criterion 7, the manual usability judgement, is
     unaffected either way.
* **Why they were not changed:** the owner ruled on two named criteria. Acting
  on these two without them would be the planner answering its own question.
* **Blocks:** readying T-070. T-070 carries a do-not-ready note in its own
  `notes` pointing here.
* **No longer blocks T-029 (2026-11-09).** T-029's criterion 6 was rewritten
  so that it holds under either answer: it asserts that the destroy dialog
  renders the two catalogue entries `destroy.limitLostKey` and
  `destroy.limitBackups` in both languages, compared against the imported
  catalogues, and nothing about their words, which T-029's manual criterion 17
  leaves to the owner. That is how T-088, T-089 and T-093 already test UI
  copy. The question itself is not answered by this; it stays open for T-070.
* **Status:** open

### Q-044 Accept ADR 0026: the design artifacts are the visual authority

* **Question:** Accept ADR 0026 as written? It records three things the owner
  asked for (follow the design system, the owner console canvas and the heir
  pages canvas) and adds the mechanics: each artifact pinned by version id
  (`1794044288-b54c`, `1794044222-bc98`, `1794044284-eb8e`); the design system's
  `tokens.json`, `tokens.css` and `bundle.css` copied verbatim into
  `web/src/design/` and never edited there; no colour, length or font literal
  and no inline style anywhere else under `web/src/`, checked by
  `make check-design-tokens`; every open frontend task naming the artboards and
  tokens it implements in a `design` field the validator checks.
* **What acceptance is really about:**
  * **The order of authority**: an accepted ADR, then the design system, then
    the canvas boards. Three boards contradict accepted ADRs (vault documents
    against ADR 0015, the activated dashboard against ADR 0023's late
    cancellation, the check-in page without ADR 0023's code field); under this
    order the ADRs win until you change the board or supersede the ADR. The
    full list is the disagreement table in ADR 0026.
  * **The design system over the boards on styling**: the owner canvas uses
    off-scale paddings (20px, 14px), an opacity for disabled buttons and a
    `btn-danger-outline` class the design system does not define. The design
    system wins.
  * **The canvases' design-system pin** (`1792946897-cda4`) is older than the
    current one. Measured 2026-11-07: every colour and shadow the owner canvas
    declares equals the current token, and every class and property the heir
    canvas uses exists in the current files. The drift does not matter for
    tokens; the current version is the pin.
  * **Whether the validator may read two `.md` files** (added 2026-11-07,
    before readying T-086). ADR 0026 section 9 has every `make validate-tasks`
    check that each pinned version id in `docs/design/pins.json` appears in
    ADR 0026's own text, and T-086 also checks that a design gap cites a
    `### Q-NNN` heading that exists in this file. Neither asserts over what the
    prose *says* -- they match identifiers so the registry cannot drift from
    the ADR's pin table -- but both open a document, which Q-040's letter
    covers. (a) keep both, read as identifier checks outside Q-040;
    (b) drop the ADR cross-check, so `pins.json` alone holds the pins and
    ADR 0026 section 9 and its Confirmation are amended, keep the question-id
    check; (c) drop both. **Recommended: (a)** -- a pin that exists in two
    places with nothing tying them together is how they drift; but this is
    yours to rule under Q-040, so T-086 waits on it.
* **Options:** accept · amend first (say what) · reject.
  **Recommended: accept.**
* **Recorded in:** ADR 0026.
* **Blocks:** T-086, T-087, T-088, T-089, T-091 (each says not to ready before
  this is answered). T-090 does not wait on it.
* **Deferred (2026-11-07):** the owner said it will be handled in a separate
  PR. Not answered; ADR 0026 stays `proposed`.
* **Answer (2026-11-07T20:40:03Z, as relayed from the owner's chat by the
  orchestrating session):** "Accept the adr" -- ADR 0026 accepted as written.
* **Applied in:** ADR 0026 `status: accepted`; its row in
  `docs/adr/README.md`; T-086 log entry 2026-11-07.
* **Answer on the `.md`-reading checks (2026-11-07T20:43:22Z, as relayed from
  the owner's chat by the orchestrating session):** "B" -- option (b): drop the
  ADR cross-check, so `docs/design/pins.json` alone holds the pins; amend
  ADR 0026 section 9 and its Confirmation; keep the question-id check.
* **Applied in:** ADR 0026 sections 1 and 9 (new amendment subsection) and its
  Confirmation; its row in `docs/adr/README.md`; T-086 (registry check removed
  from scope.in and the DoD, moved to scope.out; moved to `ready`), log entries
  2026-11-07; stale notes refreshed on T-087, T-088, T-089 and T-091.
* **Status:** answered

### Q-045 Fonts: where do the font files come from?

* **Question:** The design system self-hosts Source Serif 4, Atkinson
  Hyperlegible Next and Atkinson Hyperlegible Mono, and its brand book says all
  four files are under the SIL Open Font License. That claim was not verified,
  and the files' provenance is unknown: their names are not the upstream
  release names, so they may have been converted or subset. Source Serif's
  licence is reported to reserve the font name "Source", so a modified file
  shipped under that name would breach it, and a commit is irrevocable
  (ADR 0001).
* **Options:** (a) take each family unmodified from its upstream release
  (Adobe's `source-serif`, the Google Fonts Atkinson Hyperlegible Next and Mono
  repositories), with its licence text beside it and a SHA-256 pin, and a
  command that re-downloads and compares · (b) commit the artifact's files as
  they are · (c) no font files; the system fonts named in each token's stack.
  **Recommended: (a).** It is the only option whose licence and provenance a
  third party can check. (b) publishes forever a file nobody can trace. (c) is
  safe and is the interim state, but it loses the mono family's reason for
  being there: telling 0 from O in a share copied by hand.
* **Also asked:** if (a), confirm the exact upstream repositories and releases;
  T-092's criterion 2 names the planner's best reading and is rewritten to your
  answer before work starts.
* **Recorded in:** ADR 0026 section 5; T-092's notes.
* **Blocks:** T-092.
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** option **(a)**: each family taken upstream and
  unmodified, with its licence text, SHA-256 pins, and a command that
  re-downloads and compares. The owner **did not confirm** the exact upstream
  repositories or releases.
* **Applied in:** ADR 0026 section 5 (the pending wording replaced by the
  decision); T-092 (why, scope, notes, manual check; criterion 2 flagged as
  awaiting the confirmation below), log entry 2026-11-07.
* **Answer to the part left open (2026-11-08T23:33:43Z by `make now`, 2026-11-09
  in the owner's local time; as relayed from the owner by the orchestrating
  session):** "Confirm" -- the font list of the planner's research report, which
  was:
  * Source Serif 4 from `adobe-fonts/source-serif` release `4.005R`, asset
    `source-serif-4.005_WOFF2.zip` (SHA-256
    `af10e80dcd2296748b04cb9917db9f7ba0ae65101165fd2f0c16b9812d9abd28`),
    member `source-serif-4.005_WOFF2/VAR/SourceSerif4Variable-Roman.ttf.woff2`
    (SHA-256 `940a76eda1388de39d38c8e7a79bf6ea058a387faee0a9f33c8d25c6ba05e1be`);
    licence `LICENSE.md` at tag `4.005R`;
  * Atkinson Hyperlegible Next and its Italic from
    `googlefonts/atkinson-hyperlegible-next` at commit
    `7925f50f649b3813257faf2f4c0b381011f434f1`,
    `fonts/webfonts/AtkinsonHyperlegibleNext[wght].woff2` and
    `fonts/webfonts/AtkinsonHyperlegibleNext-Italic[wght].woff2`; licence
    `OFL.txt` at that commit;
  * Atkinson Hyperlegible Mono from
    `googlefonts/atkinson-hyperlegible-next-mono` at commit
    `154d50362016cc3e873eb21d242cd0772384c8f9`,
    `fonts/webfonts/AtkinsonHyperlegibleMono[wght].woff2`; licence `OFL.txt`
    at that commit.

  The owner also accepted that renaming a vendored file to the design
  system's file name is not modifying the font (bytes and internal font name
  unchanged), and the choice of the `.ttf.woff2` Roman over the `.otf.woff2`
  one. Every hash was re-derived from a fresh download on 2026-11-08 before it
  was written into T-092. There is no repository named
  `googlefonts/atkinson-hyperlegible-mono`; that candidate is dropped.
* **Applied in:** ADR 0026 section 5 (dated amendment naming the confirmed
  repositories); T-092 (criteria 2 to 4 rewritten to the confirmed sources and
  hashes, scope and notes; moved to `ready`), log entries 2026-11-08.
* **Status:** answered

### Q-046 Publish the brand book and the canvases in the repository?

* **Question:** ADR 0026 copies into the repository only what the build needs
  (`tokens.json`, `tokens.css`, `bundle.css`) and records the rest by address
  and version. The brand book (content rules, vocabulary, accessibility), the
  fourteen component pages and the twelve artboards stay in your account, so a
  juror or contributor cannot see what the screens were judged against.
* **Options:** (a) keep them out, as ADR 0026 defaults · (b) commit the brand
  book and the component pages under `docs/design/` · (c) also commit the
  canvases.
  **Recommended: (b)**, after you have read them once more as a published
  document: the content rules are good documentation for criterion 5 and carry
  nothing sensitive. The canvases load Google Fonts and hold sample names and
  phone numbers, so (c) needs that cleaned first. The default stays (a)
  because a file can be added later and never withdrawn.
* **Recorded in:** ADR 0026 section 3.
* **Blocks:** nothing.
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** the brand book only, later. The default
  stays "not committed" for now. The brand book and the component pages are to
  go under `docs/design/` after the owner re-reads them as a published
  document. The canvases are not published.
* **Applied in:** ADR 0026 section 3. No task is created now; one is written
  when the owner says the re-read is done.
* **Status:** answered

### Q-047 Vault documents: write-only with clear titles, or ADR 0015?

* **Question:** The owner console's `Vault.dc.html`, `AddDocument.dc.html` and
  `DestroyDialog.dc.html` draw a vault that opens without its password, lists
  each document's title and seal date, deletes a document without the
  password, counts documents on the dashboard, and says "nobody can read it
  here, not even you". ADR 0015 (accepted) says titles are sealed with their
  bodies, that adding, listing, reading and deleting all need the vault
  password, and that the owner can read with it. The design system's VaultList
  page agrees with the ADR ("Open leads to the vault password prompt").
* **Options:** (a) ADR 0015 holds: a password prompt first, then the board's
  list as the opened view, plus a way to read; the boards are redrawn or read
  that way · (b) the boards hold: documents become write-only for the owner,
  titles and dates are stored in clear, delete needs only the login; a new ADR
  amends ADR 0015 and says what a copy of the disk then reveals · (c) a mix,
  say what.
  **Recommended: (a).** Clear titles are exactly what ADR 0015's "a copy of the
  disk alone must not reveal any document" was protecting, and "I cannot read
  my own vault" is a surprise for an owner who wants to check what they left.
  The board's write-only stance is defensible, but it is a product decision
  with a security cost and belongs in an ADR, not in a mockup.
* **Recorded in:** ADR 0026 disagreement rows 1 and 2; T-029's `design` gap.
* **Blocks:** T-029's screens matching their boards; the document count on
  T-088's vault rows.
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** ADR 0015 holds (option (a)).
* **Applied in:** ADR 0026 rows 1 and 2; T-029 (design gap restated as how
  the Vault, AddDocument and DestroyDialog boards are read; new criterion 10,
  listing and deleting refused without the open vault); T-088 (vault rows
  carry no document count; the count is shown only inside the opened vault,
  T-029). Log entries 2026-11-07. On 2026-11-09 the server side of T-029 was
  split into T-094, and the refusal without the open vault is its criterion 7,
  widened to adding and reading.
* **Status:** answered

### Q-048 May the check-in page show the last check-in to whoever holds the link?

* **Question:** `CheckIn.dc.html` shows "Last check-in 12 Oct 2026, 09:14"
  before the button is pressed. That page is reachable without a login, so the
  date would be served to anyone holding the link: you, a mail gateway that
  opens links on its own, or whoever reads your mail.
* **Options:** (a) do not show it; the page says only that pressing the button
  checks you in · (b) show it, since a holder of the live link can already
  check you in, which is far more than learning a date · (c) show it only after
  the button is pressed.
  **Recommended: (a).** It adds little to a page whose whole job is one button,
  and it is the one datum a scanner or a reader of your mail learns without
  acting. (c) is harmless and could be added later.
* **Recorded in:** ADR 0026 disagreement row 7; T-090 scope.out; T-091's
  `design` gap.
* **Blocks:** one line of T-091's page; T-090 leaves the read unchanged until
  then.
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** do not show it (option (a)).
* **Applied in:** ADR 0026 row 7; T-090 (scope states the decision; criterion
  5 is its guard); T-091 (scope.out, design gap, manual criterion 8). Log
  entries 2026-11-07.
* **Status:** answered

### Q-049 Five states no artboard draws

* **Question:** Accepted decisions need screens the canvases do not draw: the
  final grace period (T-064), the duress freeze (T-068), the check-in code
  field (T-067), the settings pages (Q-035, T-071's pages), and what an heir
  sees on opening a link after a late check-in cancelled the activation
  (ADR 0023 clause 5, T-034). Should they be drawn before they are built?
* **Options:** (a) build them in the design system's vocabulary (its
  SwitchStatus, Callout and Field) and judge them through each task's manual
  criterion · (b) draw them first, as new boards of the pinned canvases; each
  task waits for its board · (c) (a) now, and draw any you dislike afterwards.
  **Recommended: (c).** The design system is detailed enough to build them
  consistently, and none of these tasks is ready yet; drawing the duress freeze
  in particular needs care with what it must not say, which is easier to judge
  on a working screen.
* **Recorded in:** ADR 0026 disagreement row 13; the `design.gaps` of T-034,
  T-064, T-067, T-068 and T-091.
* **Blocks:** nothing, on reading (a) or (c).
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** option **(c)**: build them now in the
  design system's vocabulary, and redraw any the owner dislikes afterwards.
* **Applied in:** ADR 0026 row 13; the `design.gaps` of T-034, T-064, T-067,
  T-068 and T-091. Log entries 2026-11-07. T-071's `design.no_board` already
  reads this way and was not touched.
* **Status:** answered

### Q-050 Which Spanish register do the heir pages use?

* **Question:** `Unlock-es-phone.dc.html` addresses the heirs in the plural
  familiar form, as a group: "Abrid lo que Ana os dejó", "Reuníos, pegad
  vuestras claves aquí y abridlo juntos". That is natural in Spain and reads as
  foreign or overly familiar in most of Latin America, where the plural is
  "ustedes". The owner pages address one person, so the question is only the
  heirs'.
* **Options:** (a) "vosotros", as drawn · (b) "ustedes" ("Abran lo que Ana les
  dejó") · (c) address each heir in the singular ("Abre…" or "Abra…"), since
  each person reads it, even when they sit together.
  **Recommended: (b).** The contest is Spanish, but the user base the project
  hopes for is wider, and "ustedes" is correct everywhere, if slightly formal
  in Spain. (a) is right if the audience is Spain first, and the owner knows
  that better than the planner.
* **Recorded in:** ADR 0026 disagreement row 12; T-034's `design` gap.
* **Blocks:** T-034's Spanish copy.
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** "ustedes" (option (b)).
* **Applied in:** ADR 0026 row 12; T-034 (scope.in, design gap, manual
  criterion 8, new criterion 11 that fails on the board's "vosotros" forms).
  Log entry 2026-11-07.
* **Status:** answered

### Q-051 One confirmation on the secrets screen, instead of a tick per secret

* **Question:** The secrets screen built in T-028 asks for an "I stored it"
  tick beside every secret, and then a final confirmation. `Secrets.dc.html`
  and the design system's OneTimeSecrets page draw one checkbox ("I have stored
  the vault password, the destruction key and every heir's share…") gating
  the button. T-028's DoD required only an explicit confirmation, so the ticks
  were an implementation choice.
* **Options:** (a) one checkbox, as drawn · (b) keep the ticks and the
  confirmation.
  **Recommended: (a)**, and T-089 is written that way. The sentence of the one
  checkbox names every kind of secret, Copy and Download remain beside each,
  and five more checkboxes on the screen where the design system says ease of
  use is won or lost are a cost. If (b), T-089 criterion 5 is rewritten before
  it starts.
* **Recorded in:** ADR 0026 disagreement row 9; T-089's `design` gap.
* **Blocks:** T-089 criterion 5.
* **Answer (2026-11-07, as relayed from the owner's chat by the orchestrating session; not verbatim):** one checkbox (option (a)).
* **Applied in:** ADR 0026 row 9; T-089 stays as written, its conditional
  wording removed. Log entry 2026-11-07.
* **Status:** answered

### Q-052 May a throttled login answer distinctly from a wrong password?

* **Question:** After five failed logins, `crates/server/src/throttle.rs`
  refuses every login for up to 15 minutes, the right password included. The
  login handler in `crates/server/src/router.rs` answers that refusal with the
  same 401 body as a wrong password, on purpose: its comment says that an
  instance is under attack is not something it should confirm to the attacker.
  The cost is the owner's: while throttled, the login screen tells them their
  correct password does not match, and the copy can only guess the numbers.
* **Options:** (a) a throttled attempt answers 429, decided before any
  credential is compared, and every refused login carries the limit and the
  window so the copy reads them; a right and a wrong password still get
  byte-identical answers while throttled, and a wrong username and a wrong
  password still get the same 401 (ADR 0015) · (b) keep the single 401; it
  carries the two numbers, and the screen uses one title true of both cases
  ("Could not log you in").
  **Recommended: (a).** What it tells an attacker is that the window is
  closed, which they learn anyway from the five failures they just made; it
  reveals nothing about the password, because the throttle answers before
  comparing. What it gives the owner is a screen that does not tell them a
  correct password is wrong. The throttle is global, so anyone can trigger it;
  under (b) the owner locked out by someone else is told to recheck a password
  that is right.
* **Recorded in:** T-093 notes and scope.in (planned on (a) as an assumption).
* **Blocks:** T-093 criteria 12 and 19, rewritten under (b); T-093 is not
  readied while this is open.
* **Answer (2026-11-08T19:59:00Z, as relayed from the owner by the orchestrating
  session):** option (a) -- a throttled login answers 429.
* **Applied in:** T-093 (the assumption in scope.in and notes now stands;
  the conditional plan for (b) removed from its notes; moved to `ready`), log
  entries 2026-11-08.
* **Status:** answered

### Q-042 Spanish quotations in ADRs: an exception to ADR 0010, or a defect in the check?

* **Where it is recorded:** `docs/adr/0010-english-as-project-language.md`,
  section `## Amendment, 2026-11-07`, and `scripts/check_language.py`.
* **The question:** Spanish-language quotations were added to ADRs 0021 and
  0025, and `make check-language` rejected the six lines, so `make check` was
  red on clean `main` and **no task could close**.
* **The options put forward:** (a) list the two ADRs as skipped files, the way
  the Spanish user documentation is; (b) teach the check to skip quoted
  speech; (c) translate the quotations and lose the quoted record.
* **First answer, 2026-11-07:** option (b). Applied as `strip_quoted_speech`
  in `scripts/check_language.py`, exempting the span between the double quotes
  of a quotation opening on a blockquote line, and recorded as a scoped
  exception in ADR 0010.
* **Superseded the same day by Q-054.** With no quotation of any conversation
  left in the repository there is nothing for the exemption to cover, so both
  the code and the ADR amendment were withdrawn and `check-language` is strict
  again.
* **Blocks:** nothing. It unblocked `make check` for every task while it stood.
* **Status:** **answered 2026-11-07, then superseded by Q-054**

### Q-043 How is a no-network test expressed, now Compose removed the flag?

* **Where it is recorded:** the `T-063` log and notes, and `docker/Dockerfile.dev`.
* **The question:** T-063 criterion 5 runs the server test file with the
  network disabled, which is the guard that nothing in that task reaches the
  SMS vendor. Its command cannot run: this machine has Compose v5.6.1, which
  removed `--network` from `docker compose run`. Independently, the components
  `rustfmt` and `clippy` pinned by `rust-toolchain.toml` are absent from the
  dev image, so a network-less container dies at toolchain sync before any test
  starts -- the criterion could never have passed on a clean image.
* **The options put forward:** (a) preinstall the components in
  `docker/Dockerfile.dev` and use `docker run --network none`; (b) a Compose
  service declaring `network_mode: none`; (c) drop the guard.
* **Answer, 2026-11-07:** option (a), which also ends a standing drag --
  every container run re-downloading those components.
* **How it was applied:** `RUN rustup component add rustfmt clippy` in
  `docker/Dockerfile.dev`, and a `make test-offline` target wrapping `docker
  run --rm --network none`, which resolves the Compose project through
  `scripts/compose_project.sh` so it works from any worktree. T-063's criterion
  5 keeps its property word for word and only changes its command.
* **Blocks:** nothing any more. T-063 returned to `review`.
* **Status:** **answered 2026-11-07, applied**

### Q-054 Do verbatim quotations of the owner's words belong in the repository?

* **Id:** first recorded as Q-045, which collided with the ADR 0026 questions;
  commit messages may cite the old id.
* **Where it is recorded:** `docs/adr/0010-english-as-project-language.md`,
  `## Amendment, 2026-11-07`; this file's rule at the top; ADRs 0015, 0016,
  0017, 0021, 0023, 0024 and 0025.
* **The question:** Q-042 had just taught `scripts/check_language.py` to exempt
  quoted speech so that decision records could carry the owner's own words in
  Spanish. That made the repository a place where conversations are stored and
  tested. The question put was whether such quotations belong there at all.
* **Answered 2026-11-07: no.** No verbatim quotation of anyone's words belongs
  in the repository — no test over conversations and none over documentation,
  because the only thing checkable deterministically and for real is the code.
  Two things follow, both decided rather than inferred:
  1. **Keep the decision, drop the conversation.** What was decided and the
     technical reasoning behind it stay, written in neutral English as a
     property of the system. Who said it, and in what words, goes. ADRs still
     explain *why*: the narrower option of stripping the reasoning too was
     declined.
  2. **The quoted-speech exemption is withdrawn.** With no quotations left
     there is nothing to exempt, and unexercised code rots.
* **How it was applied, 2026-11-07:** `strip_quoted_speech` removed from
  `scripts/check_language.py`, which is strict again; ADR 0010's amendment
  rewritten to record the rule rather than the exemption; the quoted blocks in
  ADRs 0015, 0016, 0017, 0021, 0023, 0024 and 0025 and in this file rewritten
  as statements of what the system does and why. **Task logs are append-only
  and were not touched**, so a log that quotes keeps its text; the rule binds
  what is written from now on.
* **Blocks:** nothing. It binds every future ADR, question entry and document.
* **Status:** **answered 2026-11-07, applied**

### Q-055 One repo-wide `make check` per task, or one shared gate?

* **Where it is recorded:** this entry; `docs/tasks/SCHEMA.md` (a full-suite
  command is valid once per DoD); raised by the PR #22 review.
* **The question:** 83 task files carry a `make check` criterion, twelve of
  them moved to `done` by PR #22. One condition unrelated to any of them -- the
  macOS ownership precondition fixed by T-097 -- turned all twelve DoDs red at
  once, and re-verifying each closed task then reports a failure that belongs
  to none of them. The same gate is already a standing merge condition in
  `CLAUDE.md` (the orchestrator merges only when `make check` is green), so the
  per-task criterion duplicates it.
* **Options:**
  (a) keep it as it is: every DoD ends with `make check`;
  (b) the gate lives once: the verifier runs `make check` on every
  verification and the orchestrator merges only on green, as `CLAUDE.md`
  already requires; new tasks stop carrying it, open tasks drop it when next
  readied, done tasks keep theirs as the record of how they were verified, and
  `make validate-tasks` rejects it in a new DoD;
  (c) keep it in every DoD, but `make verify` on a `done` task skips generic
  criteria, so re-verifying closed work measures only its own properties.
  **Recommended: (b).** It is the one that makes a red DoD mean something about
  its task; the cost is that a DoD alone no longer shows the whole repository
  was green when the task closed, so the verifier's pass note has to say it ran
  `make check` and on which host. (c) keeps the duplication and only hides it
  on re-verification.
* **Blocks:** nothing. Until it is answered new tasks keep the criterion, as
  T-097 does.
* **Status:** open

### Q-056 Accept ADR 0027: an opened vault does not stay open

* **Where it is recorded:** `docs/adr/0027-an-opened-vault-does-not-stay-open.md`
  (status `proposed`); its index row in `docs/adr/README.md`; a pointer at the
  top of ADR 0023; T-062 (rewritten) and T-098 (`scope.out`, log).
* **What the owner already decided on 2026-11-27**, and what is therefore not in
  question: an opened vault does not stay open; every unlock needs the heirs'
  keys again; the instance keeps no record that a vault was opened. T-098
  criterion 6 stands unchanged.
* **What the ADR derives, and what acceptance is really about:**
  * **A check-in after activation closes every vault, whenever it arrives**,
    including vaults the heirs have already unlocked. ADR 0023 clause 5 ended
    the owner's veto at the moment a vault opened; without a record the instance
    cannot tell an opened vault from an unopened one, so the veto now lasts as
    long as the activation does. This only ever moves the switch in the safe
    direction.
  * **The owner cannot learn whether heirs downloaded a vault.** After a late
    check-in the instance knows the switch had activated and the heirs were
    notified, nothing more. The dashboard (T-064) can say the contents may have
    been downloaded, never whether they were.
  * **Heirs who lose the zip can unlock again only while the activation
    stands.** After a check-in they cannot until the switch activates again.
* **Options:** (a) accept -- a late check-in closes every vault (option O2 of
  the ADR) · (b) instead withdraw the late veto: a check-in after activation
  cancels nothing (ADR 0023's C1, also consistent with keeping no record) ·
  (c) amend first (say what).
  **Recommended: (a).** It is the only reading that keeps both the decision of
  2026-11-27 and the late veto chosen in ADR 0023; (b) would undo a choice the
  owner made and did not revisit.
* **Blocks:** T-062 may not be readied until this is answered. Nothing else.
* **Answered 2026-11-27:** **(a), ADR 0027 accepted.** A check-in after
  activation closes every vault, whether or not heirs have already unlocked it,
  and the instance keeps no record of an unlock. It is the only reading that
  keeps both the decision that an opened vault does not stay open and the late
  veto ADR 0023 chose; withdrawing the veto (b) would undo a choice that was not
  revisited. The costs ADR 0027 states are accepted with it: the owner cannot
  learn whether heirs downloaded a vault, and heirs who lose the zip can unlock
  again only while the activation stands. Applied: ADR 0027 `accepted`, its
  index row and ADR 0023's index row and pointer paragraph updated; T-062's
  condition on this question is met (it still depends on T-061 and T-098).
* **Status:** **answered 2026-11-27**

### Q-057 Which form of a share is canonical, and who translates the other?

* **Where it is recorded:** T-098 and T-034 logs (2026-11-27); this entry.
* **The facts:** a share exists in two encodings of the same `Share` record.
  * The owner hands each heir **compact JSON**: `encode_share` in
    `crates/server/src/vaults.rs` (line 179), downloaded as
    `<vault>-share-<heir_id>.json` (`web/src/components/VaultSecrets.vue`,
    line 51). Accepted ADR 0026 gap row 11 records this as the share's format,
    and the `Share` rustdoc (`crates/core/src/threshold.rs`, lines 29-35)
    says its metadata travels in clear so a holder can read what the share is
    about.
  * The core's `recovery::unlock` reads only the **one-line text form**,
    `ETERNIA-SHARE-1:` plus base64url of the same JSON
    (`crates/core/src/recovery.rs`, lines 14-51), built to survive email and
    print with a versioned prefix.
  * T-098 bridges the two in the server: `as_share_text` in
    `crates/server/src/unlock_routes.rs` (line 176) rewrites an input
    that parses as a JSON share into the text form and passes anything else
    through; the core alone judges usability. This complies with ADR 0015's
    Unlock section (each input judged on its own, one opaque failure) and adds
    no oracle: the response does not depend on which form was pasted.
* **What is not settled:** no accepted ADR says which form is canonical. ADR
  0015 asks for "a line of text and a downloadable file", which compact JSON
  satisfies, and nothing names the text form at all. The bridge is correct,
  but the knowledge of what a share looks like now lives in two crates.
* **Options:**
  * (a) Leave it: JSON is handed out, the server translates, both forms are
    accepted. No work.
  * (b) The text line becomes canonical: `vaults.rs` hands out
    `ETERNIA-SHARE-1:` lines (a `.txt` download), ADR 0026 row 11 is amended,
    and the server bridge stays only for shares already handed out. The heir
    can no longer read their own name, date or split on the share without a
    tool, against the `Share` rustdoc and ADR 0012's point that a holder can
    tell whether a share belongs to the current split.
  * (c) JSON stays canonical and the core learns it: `recovery::unlock` (or
    `share_from_text`) accepts both forms, with core tests for each and for
    their equivalence; the server bridge is removed. One crate owns the share
    format; no accepted ADR changes. A small task in `crates/core` and
    `crates/server`, under ADR 0020's mutation cadence.
  **Recommended: (c).** The readable form is what accepted ADRs and the
  rustdoc already describe, and the format belongs to the engine, not to the
  HTTP layer. (a) is acceptable for the contest; (b) costs the heirs
  readability for a robustness the JSON line already mostly has.
* **Blocks:** nothing. T-098 ships the bridge as built; T-034 sends inputs as
  entered and must not filter by form (its scope and criterion 9). A task for
  (b) or (c) is written once this is answered.
* **Answered 2026-11-27:** **(c).** The compact JSON the owner hands out stays
  the canonical form of a share, because it is the readable form accepted ADR
  0026 and the `Share` rustdoc already describe, and a holder can read their
  name, date and split from it without a tool. The core learns to read it:
  `share_from_text`, and through it `recovery::unlock`, accepts both the JSON and
  the `ETERNIA-SHARE-1:` line, with core tests for each form and for their
  equivalence, so the share format is owned by the engine and not by the HTTP
  layer. The server's bridge (`as_share_text` in
  `crates/server/src/unlock_routes.rs`) is removed. No accepted ADR changes.
  Applied as T-099, which depends on T-098; T-034's scope line is updated to
  point at it.
* **Status:** **answered 2026-11-27**
### Q-058 A sandbox key proves the API, not delivery: is a live key spent on the phone?

* **Question:** The owner holds a **seven.io sandbox API key**. T-076 spends it
  on the question T-063's stub structurally cannot answer — whether the live
  endpoint, the `X-Api-Key` header, the `to`/`text` form fields and the
  success-code parsing really match what the client sends. It deliberately does
  **not** claim to prove delivery, because seven.io's own help page states that
  *"requests made with a sandbox API key don't send real messages and don't use
  any paid products"* (read 2026-11-07). **No phone rings on a sandbox key.**
  So: is a **live** key ever used, once, to confirm that a text message
  actually arrives on the owner's phone?
* **Why it is asked rather than decided:** it costs money and sends a real
  message to a real number, and both are the owner's to authorise. It is also
  the only way to close the gap, and this product's worst failure mode is
  silence — a switch that never reaches its owner fails exactly like one that
  was never configured.
* **Options:** (a) leave it at the sandbox; the API is proven, delivery is
  taken on the vendor's word · (b) one live send before 10 Feb 2027, as a task
  with a `manual` criterion the owner closes by confirming the message arrived
  on their phone · (c) a live send wired into the install flow, so every owner
  proves their own delivery once at setup.
  **Recommended: (b) for the entry, and (c) noted as the better product.**
  (b) is cheap, bounded and the only thing that can honestly be claimed as
  end-to-end delivery. (c) is what a non-technical owner actually needs — ADR
  0024 already names "a page can validate them by sending a test message" as
  the reason credentials are in the interface — but it is a larger surface and
  needs its own task either way.
* **Recorded in:** this entry; `docs/tasks/backlog/T-076.json` (`scope.out`
  and the notes paragraph on the sandbox).
* **Blocks:** nothing. T-076 is fully executable on the sandbox key.
* **Status:** open

### Q-059 An heir with no email is never told: what should the owner be asked for?

* **Question:** The create-vault form says an heir's email and phone "can be
  left empty for now". There is no way to add them later (no route edits an
  heir), and heirs are told of an activation by mail only, so an heir created
  without an email never learns the vault is ready, and nothing tells the
  owner so. Testing a running instance, the owner saw such an heir "notified"
  to an empty address and logged as accepted. T-108 stops that under every
  answer: no notice goes to no address, and the log says the heir was not
  notified. What should the owner be asked for at creation?
* **Options:** (a) an email is required for every heir; the phone stays
  optional · (b) the email stays optional, and the form, the vault and the
  dashboard warn that an heir without one will not be told · (c) at least one
  heir per vault must have an email, the others are warned about as in (b) ·
  (d) heirs without an email are told by SMS through the configured SMS
  providers.
  **Recommended: (a).** Telling the heirs is the switch's whole purpose; an
  heir who is not told depends on another heir to learn the vault is ready,
  and under the one-sitting unlock (Q-032) every heir needed must be on the
  page at once. With no way to add an email later, "for now" cannot be kept.
  (b) and (c) leave the owner a trap with a warning on it; (d) is a larger
  change, sending SMS to people who are not the owner, and needs its own
  task. Under (a), vaults already created with a blank email stay as they
  are: T-108 logs those heirs truthfully, and the owner would have to destroy
  and recreate the vault to add one.
* **Recorded in:** this entry; `docs/tasks/backlog/T-109.json` (written for
  (a); its notes say to rewrite it for another answer);
  `docs/tasks/ready/T-108.json` (`why` and `scope.out`).
* **Blocks:** T-109's move to ready. T-108 is ready under every answer.
* **Answered 2026-11-28:** **(a).** Every heir must have an email when a vault
  is created; the phone stays optional. Telling the heirs is what the switch is
  for, an heir who is not told depends on another heir to learn the vault is
  ready, and since no route edits an heir, an email left empty "for now" could
  never be added. Vaults already created with a blank email stay as they are:
  T-108 logs those heirs as not notified, and the owner would destroy and
  recreate the vault to add one. Applied to T-109, which was written for this
  option and is moved to ready with its DoD unchanged. T-108 still stands
  beside it, because it guards vaults that already exist and the activation
  path itself; its `why`, `scope.out` and second manual step were updated.
* **Status:** **answered 2026-11-28**

### Q-060 The unlock page's key field: a single line, or a box that shows the whole key?

* **Question:** A key is one line of 300 or more characters. T-110 fixes a
  layout bug that made each key field about 254px wide; once it fills the
  column (about 500px) it shows roughly 45 characters, still not enough for an
  heir to see that the whole key was pasted. Should the field go beyond what
  the heir-pages boards draw (single-line design-system inputs, as the owner
  confirmed in T-034 criterion 7)?
* **Options:** (a) keep the full-width single line, as the boards draw it ·
  (b) a multi-line box (the design system already styles `textarea.et-input`)
  that wraps and shows the whole key · (c) the single line plus a read-only
  echo of what was entered, wrapped below it.
  **Recommended: (b),** with one caveat the owner should weigh: a single-line
  input drops the line breaks an email client may insert into a long pasted
  line, and a multi-line box keeps them. The core trims a key's ends but not
  breaks inside it, so a key broken in the middle would fail the unlock
  opaquely. (b) therefore needs a decision on whether the page may remove line
  breaks before sending, which today's rule (T-034: each input is sent exactly
  as entered) forbids. A character count or a "looks complete" hint is not
  offered as an option: judging a key's form on the page is the per-input
  feedback T-034 rules out.
* **Recorded in:** this entry; `docs/tasks/ready/T-110.json` (`why`,
  `scope.out`).
* **Blocks:** nothing. T-110 makes the field full width under every answer;
  (b) or (c) would be a new task, and (b) amends T-034's rule on sending
  inputs as entered.
* **Answered 2026-11-28:** **(b).** Each key field on the unlock page becomes
  a multi-line box, styled by the design system's `textarea.et-input`, that
  wraps and shows the whole key, so that an heir can see the whole key was
  pasted, which no single line in the page's column allows. This is a
  deliberate departure from the heir-pages boards, which draw single-line
  inputs. The line-break caveat above was settled by the planner without
  amending T-034's rule, and without an ADR: the page still sends each input
  exactly as entered and gives no per-input feedback, and the core's
  `share_from_text` removes every carriage return and line feed before
  reading either form of a share. A single-line input never held a line break
  (browsers strip or replace them), so a key broken across lines keeps
  opening a vault as it did; the server's answer stays one of two, so no
  oracle is added; and the share format stays owned by the engine (Q-057).
  Spaces and tabs inside a share stay refused. Applied as T-114, which depends
  on T-110 (the field must first fill its column); T-110's DoD is unchanged.
  If the owner would rather the page removed the breaks, that is an amendment
  of T-034's rule and T-114 is rewritten.
* **Status:** **answered 2026-11-28**

### Q-061 Does "ustedes" reach the Spanish heir notice?

* **Question:** Q-050 settled that the heir pages address the heirs as
  "ustedes". The Spanish heir notice (`crates/server/notices/es.json`) speaks
  to one heir as "tú", which is fine, but to the group in the "vosotros" form
  ("Tú y el resto de personas nombradas tenéis que introducir vuestras
  piezas"). An heir reads the notice and then the page, in two registers.
  Does Q-050's answer extend to the notice?
* **Options:** (a) yes: the group is addressed as "ustedes" in the notice
  too, keeping "tú" for the individual heir, and a test keeps the "vosotros"
  forms out as T-034's does for the page · (b) no: the notice keeps its
  register.
  **Recommended: (a),** for one voice across everything an heir receives.
* **Recorded in:** this entry; `docs/tasks/ready/T-112.json` (`scope.out`).
* **Blocks:** nothing. T-112 changes only the vault's name; (a) would be a
  small task on the same file after it.
* **Answered 2026-11-28:** **(a).** The Spanish heir notice follows the rest of
  the tool: the group of heirs is addressed as "ustedes", as the heir pages
  are (Q-050), and the one heir the notice is written to keeps "tú", so that
  everything an heir receives speaks in one voice. Folded into T-112, which
  already edits the same notice, its pinned fixture and test file: a test
  keeps the "vosotros" forms out of the notice with a mutation criterion, and
  a separate manual criterion gives the owner the changed sentence to judge.
* **Status:** **answered 2026-11-28**
