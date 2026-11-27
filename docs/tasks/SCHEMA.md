# Task format

A task is a JSON file at `docs/tasks/<state>/<id>.json`.
**The directory IS the state.** Changing state = moving the file (`git mv`).

States: `backlog` → `ready` → `in-progress` → `review` → `done`, plus
`blocked` as a side exit from any of them.

## Fields

| Field | Req. | What it is |
|---|---|---|
| `id` | yes | `T-NNN`, sequential. Never reused |
| `title` | yes | Imperative, one line |
| `plan_step` | no | The plan step this task answers to |
| `why` | yes | Why it is being done. Without this you cannot judge whether it was solved well |
| `scope` | yes | `in`: what is included. `out`: what is explicitly NOT included |
| `dod` | yes | Definition of Done: a list of criteria **verifiable by command**. See below |
| `manual_check` | yes | 2-4 steps a **human** runs to see the work with their own eyes, and what to expect from each. Not a copy of the DoD. See below |
| `depends_on` | no | Ids that must be in `done` before starting |
| `adr` | no | ADRs that constrain this task |
| `estimate_h` | no | Estimated hours. The real budget is ~8-12 h/week |
| `notes` | no | Free-form context from the planner |
| `design` | open tasks under ADR 0017 | The artboards it implements and the tokens it uses (ADR 0026). See below |
| `log` | yes | Append-only journal. Each agent adds an entry when it acts |

## The design field

Required on a task in `backlog`, `ready`, `in-progress`, `review` or `blocked`
whose `adr` lists `0017`; `done` and `retired` tasks are not checked. T-084
predates the rule and is exempt by id. `make validate-tasks` checks it against
`docs/design/pins.json` and `docs/tasks/OPEN-QUESTIONS.md`:

- `boards`: `key/board` names, each listed under that artifact in `pins.json`.
- `tokens`: token names, each listed in `pins.json`; not empty when `boards` is not.
- `gaps` (optional): `{"what", "question"}` for a state no artboard draws;
  `question` must have a `### Q-NNN` heading in `OPEN-QUESTIONS.md`.
- `no_board`, instead of `boards`: why the task implements no artboard.

```json
"design": {
  "boards": ["owner-console/CheckIn.dc.html"],
  "tokens": ["surface-sunken", "ink", "space-4", "radius-md", "label", "secret"],
  "gaps": [{"what": "The check-in code field is not drawn", "question": "Q-049"}]
}
```

## The DoD is the contract

Every `dod` criterion has:

- `check`: what is being checked, in one sentence.
- `verify`: the **exact command** that proves it, or `"manual"` if it is a
  human judgement (usability, wording).

A DoD with unverifiable criteria is a broken DoD: the verifier cannot do its
job and the task cannot be closed with evidence. If a criterion cannot be
checked by command and is not genuinely manual, it has to be rewritten.

### Every criterion points at what proves it

Two different criteria **cannot share the same command**, generic or specific:
if the command fails, you cannot tell which of the two criteria failed. If
criteria 1, 2 and 3 all run `make check`, then satisfying one is enough to make
all three pass: the DoD distinguishes nothing and verification becomes
decorative.

Point each criterion at the test that proves it, so that it **fails
independently**:

```
bad:   "verify": "docker compose run --rm dev cargo test --test threshold"   (×3)
good:  "verify": "docker compose run --rm dev cargo test --test threshold any_k_reconstructs -- --exact"
```

`make validate-tasks` rejects DoDs that break this rule. On already closed
tasks it reports it as a **warning**, not an error: a new rule does not
retroactively invalidate work that was verified with evidence at the time. The
warning exists so the pattern does not repeat.

A full-suite command (`make check`, `make test`) is a valid criterion, but
**only once**, and in the sense of "everything is still green", not as proof of
a specific property.

## Manual verification

The DoD is for the verifier; `manual_check` is for a person. It is the short
script someone runs to **see the work with their own eyes**, and what each
command should show them:

```json
"manual_check": [
  {"step": "make test", "expect": "35 tests pass, 0 failures"},
  {"step": "make board", "expect": "T-004 appears under READY"}
]
```

Rules:

- **2 to 4 steps.** A longer list does not get run.
- Every step needs `step` (the command) and `expect` (what the person should
  see). An `expect` that only says "it works" is useless: say what appears on
  screen.
- **It is not a copy of the DoD.** The DoD proves the property to a verifier;
  this shows the result to a human. If a step is only meaningful to a machine,
  it belongs in the DoD instead.
- Write it for the task's **current state**: for `done`, what confirms the work
  is still in place today; for `ready` and `blocked`, what shows where things
  stand — including a command that fails for the right reason, when that is
  what the state actually is.
- The expectation must be **true**. Run each step before writing what it
  prints; an invented expectation is worse than no step at all.

`make validate-tasks` requires the field. As with a fragile DoD, a missing
`manual_check` on a task already in `done` is a **warning**, not an error: a
new required field does not retroactively invalidate closed work.

When a task closes, hand this script over in the chat so the user can check
the work themselves.

## Log entries

```json
{ "ts": "2026-09-09T10:00:00Z", "agent": "planner", "action": "created", "note": "..." }
```

`agent`: `planner` | `implementer` | `verifier` | `human`.
`action`: `created` | `started` | `submitted` | `passed` | `failed` | `blocked` | `unblocked` | `note`.

**An entry is never edited or deleted**, nor is its date. If an old entry is
wrong, it gets corrected **by addition**: a new entry saying what was wrong. An
append-only log whose rule is broken whenever it gets in the way is not
append-only, and then it is useless as history.

Practical consequence: if the log has inherited chronological jumps,
`make validate-tasks` reports them as a **warning** and there they stay. The
real order of events is the order of appearance in the list, not the order of
the dates.

**Dates are generated by the script, never written by hand.** An invented date
looks plausible and ends up being in the future relative to the real clock, at
which point the log stops being chronological and the history stops being
reconstructible. When creating a task by hand, use the output of:

```sh
date -u +"%Y-%m-%dT%H:%M:%SZ"
```

`make validate-tasks` **blocks** if the last entry is dated earlier than the
previous one — you just wrote that one and it can be fixed — and **warns**
about inherited jumps, which are left alone.

This asymmetry is not a lowering of the bar: it is the only way to hold both
"the log is in order" and "an entry is never edited" at the same time. A jump
already written cannot be fixed without breaking append-only, so it is
reported and documented. What is required, and blocks, is not introducing
another one.

## Example

```json
{
  "id": "T-004",
  "title": "Implement k-of-n threshold sharing",
  "plan_step": 4,
  "why": "Without sharing there is no social recovery: it is the core of the product.",
  "scope": {
    "in": ["k-of-n sharing with an audited library", "Per-share metadata"],
    "out": ["VSS (goes in T-005)", "GUI"]
  },
  "dod": [
    {
      "check": "Any combination of k shares reconstructs the secret",
      "verify": "docker compose run --rm dev cargo test --test threshold any_k_reconstructs -- --exact"
    },
    {
      "check": "k-1 shares reveal nothing",
      "verify": "docker compose run --rm dev cargo test --test threshold k_minus_one_reveals_nothing -- --exact"
    },
    { "check": "Clippy clean", "verify": "make lint" }
  ],
  "manual_check": [
    { "step": "docker compose run --rm dev cargo test --test threshold", "expect": "20 tests pass, 0 failures" },
    { "step": "grep -n vsss-rs crates/core/Cargo.toml", "expect": "the dependency is there: Shamir is not hand-rolled" }
  ],
  "depends_on": ["T-003"],
  "adr": ["0004"],
  "estimate_h": 6,
  "log": [
    { "ts": "2026-09-09T10:00:00Z", "agent": "planner", "action": "created", "note": "Plan step 4" }
  ]
}
```
