#!/usr/bin/env python3
"""Tests for the task harness.

The validator is what holds the DoD discipline in place, so it needs tests of
its own: if it stopped detecting a defect, nobody would notice until a fragile
DoD passed review.

Run: python3 scripts/test_tasks.py
"""
import ast
import base64
import contextlib
import io
import json
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import tasks  # noqa: E402

failures = []

ROOT = Path(__file__).resolve().parent.parent

LIVE_TREE = "docs/tasks"


def check(name: str, condition: bool, detail: str = ""):
    if condition:
        print(f"  OK   {name}")
    else:
        print(f"  FAIL {name}  {detail}")
        failures.append(name)


@contextlib.contextmanager
def fixture_tree():
    """A task directory the fixtures own, with one empty subdirectory per state.

    Fixtures validate here instead of the live tree: a concurrent state
    transition in `docs/tasks/` must not decide whether these tests pass.
    The directory is new on every call and removed on exit, so no fixture can
    outlive the run that wrote it.
    """
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / "tasks"
        for state in tasks.STATES:
            (root / state).mkdir(parents=True)
        yield root


def write_task(tree: Path, state: str, task: dict) -> Path:
    path = tree / state / f"{task['id']}.json"
    path.write_text(
        json.dumps(task, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    return path


def validate_tree(tree: Path):
    """Runs the validator over `tree` as a subprocess, as the CLI does."""
    r = subprocess.run(
        ["python3", "scripts/tasks.py", "validate", str(tree)],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    return r.returncode, r.stdout


def test_detects_generic_commands():
    """A command that runs a set does not prove one specific criterion."""
    for cmd in [
        "make check",
        "make test",
        "cargo test",
        "docker compose run --rm dev cargo test",
        "docker compose run --rm dev cargo test --test threshold",
        "make validate-tasks",
    ]:
        check(f"generic: '{cmd}'", tasks.is_generic(cmd))


def test_accepts_commands_that_name_one_test():
    """With --exact the command points at a test and fails on its own."""
    for cmd in [
        "docker compose run --rm dev cargo test --test threshold foo -- --exact",
        "docker compose run --rm dev cargo test --test vss bar -- --exact",
        "grep -q 'something' file.md",
        "make check-no-network",
    ]:
        check(f"specific: '{cmd[:50]}'", not tasks.is_generic(cmd))


def test_aliases_recognise_the_same_command_in_disguise():
    """Two ways of invoking the same thing must collapse to one canonical form."""
    check(
        "alias validate",
        tasks.canonical("python3 scripts/tasks.py validate")
        == tasks.canonical("make validate-tasks"),
    )
    check(
        "alias cargo test",
        tasks.canonical("docker compose run --rm dev cargo test")
        == tasks.canonical("make test"),
    )
    check(
        "different commands do not collapse",
        tasks.canonical("make lint") != tasks.canonical("make test"),
    )


def test_normalises_whitespace():
    check(
        "irrelevant whitespace",
        tasks.canonical("make   check") == tasks.canonical("make check"),
    )


def test_an_exact_duplicate_is_detected_even_when_not_generic():
    """Two criteria with the same command are not proven separately.

    Whether the command is specific makes no difference: if it fails, which of
    the two criteria failed is unknowable.
    """
    cases = [
        (["make check-no-network"] * 2, True, "non-generic duplicate"),
        (["make verify T=T-003"] * 2, True, "make verify duplicate"),
        (
            ["docker compose run --rm dev cargo test --test t a -- --exact"] * 2,
            True,
            "--exact duplicated literally",
        ),
        (
            [
                "docker compose run --rm dev cargo test --test t a -- --exact",
                "docker compose run --rm dev cargo test --test t b -- --exact",
            ],
            False,
            "--exact with different tests",
        ),
    ]
    for cmds, must_fail, name in cases:
        task = {
            "id": "T-998",
            "title": name,
            "why": "fixture",
            "scope": {"in": ["fixture"], "out": []},
            "dod": [{"check": chr(97 + i), "verify": c} for i, c in enumerate(cmds)],
            "manual_check": [
                {"step": "make board", "expect": "T-998 under BACKLOG"},
                {"step": "make validate-tasks", "expect": "reports the shared command"},
            ],
            "log": [
                {
                    "ts": "2026-09-09T12:00:00Z",
                    "agent": "planner",
                    "action": "created",
                    "note": "fixture",
                }
            ],
        }
        with fixture_tree() as tree:
            write_task(tree, "backlog", task)
            _, out = validate_tree(tree)
        detected = "T-998" in out
        check(f"duplicate: {name}", detected == must_fail)


def test_a_new_entry_with_a_made_up_date_blocks():
    """The log is append-only, so an existing disorder cannot be corrected by
    editing. Appending an entry dated before the last one can be avoided, and
    that is why it blocks."""
    base = {
        "id": "T-997",
        "title": "Ordering fixture",
        "why": "fixture",
        "scope": {"in": ["fixture"], "out": []},
        "dod": [{"check": "a", "verify": "make check"}],
        "manual_check": [
            {"step": "make board", "expect": "T-997 under BACKLOG"},
            {"step": "make validate-tasks", "expect": "reports the log ordering"},
        ],
    }

    def validate(log):
        base["log"] = log
        with fixture_tree() as tree:
            write_task(tree, "backlog", base)
            return validate_tree(tree)

    def e(ts, action="note"):
        return {"ts": ts, "agent": "planner", "action": action, "note": "x"}

    rc, out = validate([e("2026-09-09T12:00:00Z", "created"), e("2026-09-09T11:00:00Z")])
    check(
        "a new entry dated in the past blocks",
        rc != 0 and "dated before the previous one" in out,
        f"rc={rc}",
    )

    rc, out = validate(
        [
            e("2026-09-09T12:00:00Z", "created"),
            e("2026-09-09T11:00:00Z"),
            e("2026-09-09T13:00:00Z"),
        ]
    )
    check(
        "an inherited jump only warns",
        rc == 0 and "inherited chronological" in out,
        f"rc={rc}",
    )

    rc, out = validate([e("2026-09-09T12:00:00Z", "created"), e("2026-09-09T13:00:00Z")])
    check(
        "a log in order raises nothing",
        rc == 0 and "T-997" not in out,
        f"rc={rc}",
    )


def test_manual_check_is_required_but_does_not_break_closed_tasks():
    """`manual_check` is required, yet adding a required field must not turn
    every already closed task into an error. On an open task a missing one
    blocks; on `done` it warns, like every other inherited defect."""
    good = [
        {"step": "make test", "expect": "35 tests pass"},
        {"step": "make board", "expect": "T-996 under BACKLOG"},
    ]

    def task(mc):
        t = {
            "id": "T-996",
            "title": "manual_check fixture",
            "why": "fixture",
            "scope": {"in": ["fixture"], "out": []},
            "dod": [{"check": "a", "verify": "make check"}],
            "log": [
                {
                    "ts": "2026-09-09T12:00:00Z",
                    "agent": "planner",
                    "action": "created",
                    "note": "fixture",
                }
            ],
        }
        if mc is not None:
            t["manual_check"] = mc
        return t

    def validate(state, mc):
        with fixture_tree() as tree:
            write_task(tree, state, task(mc))
            return validate_tree(tree)

    rc, out = validate("backlog", None)
    check(
        "manual_check missing on an open task blocks",
        rc != 0 and "missing 'manual_check'" in out,
        f"rc={rc}",
    )

    rc, out = validate("done", None)
    check(
        "manual_check missing on a closed task only warns",
        rc == 0 and "missing 'manual_check'" in out,
        f"rc={rc}",
    )

    rc, out = validate("backlog", good)
    check(
        "a well-formed manual_check raises nothing",
        rc == 0 and "T-996" not in out,
        f"rc={rc}",
    )

    rc, out = validate("backlog", [{"step": "make test"}])
    check(
        "a step without 'expect' blocks",
        rc != 0 and "has no 'expect'" in out,
        f"rc={rc}",
    )

    rc, out = validate("backlog", [{"expect": "something"}])
    check(
        "a step without 'step' blocks",
        rc != 0 and "has no 'step'" in out,
        f"rc={rc}",
    )

    rc, out = validate("backlog", good * 3)
    check(
        "more than 4 steps blocks on an open task",
        rc != 0 and "keep it to 2-4" in out,
        f"rc={rc}",
    )


def test_a_prose_satisfiable_grep_is_rejected():
    """A grep for a bare term over a file that also carries prose survives the
    removal of what it verifies: any sentence mentioning the term satisfies it.

    Checked end to end through `scripts/tasks.py validate`, not by calling the
    predicate: a criterion that only asserted a label could be satisfied with
    no validator behind it, which is the very defect this rule exists to kill.
    """

    def validate(state, verify):
        task = {
            "id": "T-995",
            "title": "prose-satisfiable grep fixture",
            "why": "fixture",
            "scope": {"in": ["fixture"], "out": []},
            "dod": [{"check": "integrity uses sha2", "verify": verify}],
            "manual_check": [
                {"step": "make board", "expect": "T-995 on the board"},
                {"step": "make validate-tasks", "expect": "reports the grep"},
            ],
            "log": [
                {
                    "ts": "2026-09-09T12:00:00Z",
                    "agent": "planner",
                    "action": "created",
                    "note": "fixture",
                }
            ],
        }
        with fixture_tree() as tree:
            write_task(tree, state, task)
            return validate_tree(tree)

    rc, out = validate("backlog", "grep -qE '(sha2|Sha256)' crates/core/src/integrity.rs")
    check(
        "prose-satisfiable grep is rejected",
        rc != 0 and "criterion 1 is a prose-satisfiable grep" in out,
        f"rc={rc}",
    )

    rc, out = validate("done", "grep -qE '(sha2|Sha256)' crates/core/src/integrity.rs")
    check(
        "on a closed task it only warns",
        rc == 0 and "prose-satisfiable grep" in out,
        f"rc={rc}",
    )

    rc, out = validate("backlog", "grep -qE '^use sha2::' crates/core/src/integrity.rs")
    check(
        "an anchored grep raises nothing",
        rc == 0 and "T-995" not in out,
        f"rc={rc}",
    )

    rc, out = validate(
        "backlog", "grep -q 'status: accepted' docs/adr/0007-offline-core.md"
    )
    check(
        "a key-value assertion is not a bare term",
        rc == 0 and "T-995" not in out,
        f"rc={rc}",
    )

    rc, out = validate(
        "backlog", "python3 scripts/test_tasks.py 2>&1 | grep -q 'OK   alias validate'"
    )
    check(
        "a grep over command output raises nothing",
        rc == 0 and "T-995" not in out,
        f"rc={rc}",
    )


def fixture_task(task_id: str, **overrides) -> dict:
    task = {
        "id": task_id,
        "title": "concurrency fixture",
        "why": "fixture",
        "scope": {"in": ["fixture"], "out": []},
        "dod": [{"check": "a", "verify": "make check-no-network"}],
        "manual_check": [
            {"step": "make board", "expect": f"{task_id} on the board"},
            {"step": "make validate-tasks", "expect": "the expected verdict"},
        ],
        "log": [
            {
                "ts": "2026-09-09T12:00:00Z",
                "agent": "planner",
                "action": "created",
                "note": "fixture",
            }
        ],
    }
    task.update(overrides)
    return task


def test_concurrent_validation_does_not_interfere():
    """Two validator runs over different directories decide independently.

    Each run must reach the verdict its own tree earns, at the same time as a
    run over a tree that earns the opposite one. Sharing a directory is what
    made the harness misfire: a task moving state under one run changed the
    input of another.
    """
    with fixture_tree() as clean, fixture_tree() as broken:
        write_task(clean, "backlog", fixture_task("T-994"))
        write_task(
            broken,
            "backlog",
            fixture_task("T-993", manual_check=[{"step": "make board"}]),
        )

        procs = [
            subprocess.Popen(
                ["python3", "scripts/tasks.py", "validate", str(tree)],
                stdout=subprocess.PIPE,
                text=True,
                cwd=ROOT,
            )
            for tree in (clean, broken, clean, broken)
        ]
        results = [(p.wait(), p.communicate()[0]) for p in procs]

    expected_clean = [(0, True, False), (0, True, False)]
    actual_clean = [
        (rc, "1 valid tasks" in out, "T-993" in out)
        for rc, out in (results[0], results[2])
    ]
    check(
        "concurrent validation does not interfere",
        actual_clean == expected_clean
        and all(rc != 0 and "has no 'expect'" in out for rc, out in (results[1], results[3])),
        f"clean={actual_clean} broken={[(rc, 'T-994' in out) for rc, out in (results[1], results[3])]}",
    )

    check(
        "a validator run only reads the directory it was given",
        all(
            "T-993" in out and "T-994" not in out
            for _, out in (results[1], results[3])
        ),
    )


OPEN_QUESTIONS_FIXTURE = """# Open questions

| Id | Question | Blocks | State |
|---|---|---|---|
| Q-077 | Mentioned in the table only | nothing | open |

### Q-076 A question with a heading
"""

WELL_FORMED_DESIGN = {
    "boards": ["owner-console/Dashboard.dc.html", "heir-pages/Main.dc.html"],
    "tokens": ["ink", "space-4", "title-2"],
    "gaps": [{"what": "a state no board draws", "question": "Q-076"}],
}


def validate_design(state: str = "backlog", task_id: str = "T-980", adr=("0017",), **design):
    """Validates one task under `adr` in a fixture tree with an OPEN-QUESTIONS.md.

    With no `design` keyword the task carries no 'design' field at all. The
    registry the rule reads is the repository's `docs/design/pins.json`.
    """
    overrides = {"adr": list(adr)}
    if state == "retired":
        overrides["log"] = fixture_task(task_id)["log"] + [
            {"ts": "2026-09-10T12:00:00Z", "agent": "human", "action": "retired", "note": "fixture"}
        ]
    if "design" in design:
        overrides["design"] = design["design"]
    with fixture_tree() as tree:
        (tree / "OPEN-QUESTIONS.md").write_text(OPEN_QUESTIONS_FIXTURE, encoding="utf-8")
        write_task(tree, state, fixture_task(task_id, **overrides))
        return validate_tree(tree)


def test_an_open_frontend_task_without_a_design_blocks():
    results = [validate_design(state) for state in tasks.OPEN_STATES]
    check(
        "an open frontend task without a design field blocks",
        all(
            rc != 0 and "T-980.json: has no 'design'" in out
            for rc, out in results
        ),
        f"{[(rc, out.strip()[-200:]) for rc, out in results]}",
    )


def test_a_design_naming_an_unknown_artboard_blocks():
    cases = [
        "owner-console/Nowhere.dc.html",
        "heir-pages/Dashboard.dc.html",
        "no-such-canvas/Main.dc.html",
        "design-system/Main.dc.html",
        "Dashboard.dc.html",
    ]
    results = [
        validate_design(design={**WELL_FORMED_DESIGN, "boards": [board]})
        for board in cases
    ]
    check(
        "a design naming an unknown artboard blocks",
        all(
            rc != 0 and f"unknown artboard '{board}'" in out
            for board, (rc, out) in zip(cases, results)
        ),
        f"{[(rc, out.strip()[-200:]) for rc, out in results]}",
    )


def test_a_design_naming_an_unknown_token_blocks():
    rc, out = validate_design(
        design={**WELL_FORMED_DESIGN, "tokens": ["ink", "colour-brand"]}
    )
    check(
        "a design naming an unknown token blocks",
        rc != 0 and "unknown token 'colour-brand'" in out and "'ink'" not in out,
        f"rc={rc} out={out.strip()[-300:]}",
    )


def test_a_design_gap_citing_no_open_question_blocks():
    def gap(question):
        return {**WELL_FORMED_DESIGN, "gaps": [{"what": "undrawn", "question": question}]}

    unheaded = [validate_design(design=gap(q)) for q in ("Q-077", "Q-999", "")]
    no_what = validate_design(design={**WELL_FORMED_DESIGN, "gaps": [{"question": "Q-076"}]})
    check(
        "a design gap citing no open question blocks",
        all(rc != 0 and "T-980" in out and "gap 1" in out for rc, out in unheaded)
        and no_what[0] != 0
        and "gap 1" in no_what[1],
        f"{[(rc, out.strip()[-200:]) for rc, out in unheaded + [no_what]]}",
    )


def test_a_design_with_no_board_and_no_reason_blocks():
    nothing = validate_design(design={"tokens": ["ink"]})
    empty_reason = validate_design(design={"boards": [], "no_board": "  ", "tokens": []})
    no_tokens = validate_design(design={"boards": ["owner-console/Main.dc.html"]})
    empty_tokens = validate_design(
        design={"boards": ["owner-console/Main.dc.html"], "tokens": []}
    )
    both = validate_design(
        design={**WELL_FORMED_DESIGN, "no_board": "and yet it names boards"}
    )
    check(
        "a design with no board and no reason blocks",
        all(
            rc != 0 and "names no artboard and gives no 'no_board' reason" in out
            for rc, out in (nothing, empty_reason)
        )
        and all(
            rc != 0 and "names artboards but no tokens" in out
            for rc, out in (no_tokens, empty_tokens)
        )
        and both[0] != 0
        and "both 'boards' and 'no_board'" in both[1],
        f"{[(rc, out.strip()[-200:]) for rc, out in (nothing, empty_reason, no_tokens, empty_tokens, both)]}",
    )


def test_a_design_board_that_is_not_a_string_blocks():
    rc, out = validate_design(
        design={
            **WELL_FORMED_DESIGN,
            "boards": [["owner-console/Dashboard.dc.html"], "owner-console/Nowhere.dc.html"],
        }
    )
    check(
        "a design board that is not a string blocks",
        rc != 0
        and "T-980.json: design board 1 must be a string" in out
        and "unknown artboard 'owner-console/Nowhere.dc.html'" in out,
        f"rc={rc} out={out.strip()[-300:]}",
    )


def test_a_design_token_that_is_not_a_string_blocks():
    rc, out = validate_design(
        design={**WELL_FORMED_DESIGN, "tokens": [["ink"], "colour-brand"]}
    )
    check(
        "a design token that is not a string blocks",
        rc != 0
        and "T-980.json: design token 1 must be a string" in out
        and "unknown token 'colour-brand'" in out,
        f"rc={rc} out={out.strip()[-300:]}",
    )


def test_a_design_gap_question_that_is_not_a_string_blocks():
    rc, out = validate_design(
        design={
            **WELL_FORMED_DESIGN,
            "gaps": [
                {"what": "undrawn", "question": ["Q-076"]},
                {"what": "undrawn too", "question": "Q-999"},
            ],
        }
    )
    check(
        "a design gap question that is not a string blocks",
        rc != 0
        and "T-980.json: design gap 1's question must be a string" in out
        and "gap 2 cites 'Q-999'" in out,
        f"rc={rc} out={out.strip()[-300:]}",
    )


def test_a_well_formed_design_and_the_exempt_tasks_raise_nothing():
    results = {
        "well-formed": validate_design(design=WELL_FORMED_DESIGN),
        "no_board": validate_design(design={"no_board": "server only", "tokens": []}),
        "done without design": validate_design(state="done"),
        "retired without design": validate_design(state="retired"),
        "grandfathered T-084": validate_design(state="review", task_id="T-084"),
        "not under ADR 0017": validate_design(adr=("0006",)),
    }
    check(
        "a well-formed design and the exempt tasks raise nothing",
        all(rc == 0 and "problems" not in out for rc, out in results.values()),
        f"{ {k: (rc, out.strip()[-200:]) for k, (rc, out) in results.items() if rc != 0} }",
    )


def _functions_reaching_the_live_tree(module: Path) -> set:
    """Names of top-level functions whose code reaches `docs/tasks/`.

    Reads the AST rather than the file text: a docstring mentioning
    `docs/tasks/` is prose, and a grep over the source cannot tell it apart
    from a fixture actually writing there.

    It matches three syntactic shapes inside a top-level function: a
    non-docstring string constant containing `docs/tasks`, any access to a
    name or attribute called `TASKS`, and a `cmd_validate()` call with no
    arguments. That guards against a fixture reintroducing the coupling by
    accident; it is not a barrier against code deliberately routed around it.
    Ten leak shapes were injected and reverted one at a time on 2026-09-10.
    Five fail the check: a nested function, a lambda, an f-string holding the
    live path, `Path("docs/tasks/...")`, and `cmd_validate()`. Five pass it
    while genuinely resolving to the live tree, and are known blind spots:

      * `getattr(tasks, "TASKS")` — the name never appears as a Name or
        Attribute node.
      * a module-level constant assembled from string parts, then used in a
        fixture — only top-level function bodies are scanned, so a constant
        defined outside one is out of scope.
      * `cmd_validate(None)` written explicitly — equivalent to the no-arg
        form, since `tasks_dir = TASKS if tasks_dir is None else Path(...)`,
        but it carries one argument so the no-arg rule does not fire.
      * `TASKS` aliased to another module-level name first, for the same
        reason as the assembled constant.
      * `ROOT / "docs" / "tasks"` — no single string constant contains
        `docs/tasks`, only its two segments separately.

    Closing all five means constant-folding and following module-level
    bindings, which is a static analyser rather than a fixture guard. The
    `cmd_validate(None)` case is the cheapest to close and the one worth
    revisiting first if a leak ever slips through in practice.
    """
    tree = ast.parse(module.read_text(encoding="utf-8"))
    reaching = set()

    def docstring_nodes(node):
        found = set()
        for sub in ast.walk(node):
            if isinstance(sub, (ast.Module, ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                first = sub.body[0] if sub.body else None
                if (
                    isinstance(first, ast.Expr)
                    and isinstance(first.value, ast.Constant)
                    and isinstance(first.value.value, str)
                ):
                    found.add(id(first.value))
        return found

    def reaches(node) -> bool:
        prose = docstring_nodes(node)
        for sub in ast.walk(node):
            if (
                isinstance(sub, ast.Constant)
                and isinstance(sub.value, str)
                and id(sub) not in prose
                and LIVE_TREE in sub.value
            ):
                return True
            if isinstance(sub, ast.Attribute) and sub.attr == "TASKS":
                return True
            if isinstance(sub, ast.Name) and sub.id == "TASKS":
                return True
            if (
                isinstance(sub, ast.Call)
                and not sub.args
                and not sub.keywords
                and (
                    (isinstance(sub.func, ast.Attribute) and sub.func.attr == "cmd_validate")
                    or (isinstance(sub.func, ast.Name) and sub.func.id == "cmd_validate")
                )
            ):
                return True
        return False

    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and reaches(node):
            reaching.add(node.name)
    return reaching


def note_fixture(tree: Path, state: str, log: list) -> Path:
    return write_task(
        tree,
        state,
        {
            "id": "T-996",
            "title": "Note fixture",
            "why": "fixture",
            "scope": {"in": ["fixture"], "out": []},
            "dod": [{"check": "a", "verify": "make check"}],
            "manual_check": [{"step": "make board", "expect": "T-996 listed"}],
            "log": log,
        },
    )


def test_a_note_is_appended_without_changing_state():
    """A note annotates a task wherever it is; it is not a transition."""
    created = {
        "ts": "2026-09-09T12:00:00Z",
        "agent": "planner",
        "action": "created",
        "note": "x",
    }
    for state, agent in [
        ("ready", "planner"),
        ("in-progress", "implementer"),
        ("review", "verifier"),
        ("done", "human"),
    ]:
        with fixture_tree() as tree:
            path = note_fixture(tree, state, [dict(created)])
            with contextlib.redirect_stdout(io.StringIO()):
                tasks.annotate("T-996", agent, "an observation", tree)
            after = json.loads(path.read_text(encoding="utf-8"))
            still_there = path.exists() and path.parent.name == state
            entry = after["log"][-1]
            check(
                f"a note is appended without changing state ({state})",
                still_there
                and len(after["log"]) == 2
                and entry["action"] == "note"
                and entry["agent"] == agent
                and entry["note"] == "an observation",
                f"state={path.parent.name} log={after['log']}",
            )


def test_a_note_never_rewrites_an_earlier_entry():
    """The log is append-only: earlier entries survive a note untouched."""
    earlier = [
        {
            "ts": "2026-09-09T12:00:00Z",
            "agent": "planner",
            "action": "created",
            "note": "first",
        },
        {
            "ts": "2026-09-09T13:00:00Z",
            "agent": "implementer",
            "action": "started",
            "note": "second",
        },
    ]
    with fixture_tree() as tree:
        path = note_fixture(tree, "in-progress", [dict(e) for e in earlier])
        with contextlib.redirect_stdout(io.StringIO()):
            tasks.annotate("T-996", "verifier", "third", tree)
            tasks.annotate("T-996", "planner", "fourth", tree)
        log = json.loads(path.read_text(encoding="utf-8"))["log"]
        check(
            "a note never rewrites an earlier entry",
            len(log) == 4
            and log[:2] == earlier
            and [e["note"] for e in log[2:]] == ["third", "fourth"],
            f"log={log}",
        )


def test_a_note_timestamp_comes_from_the_script():
    """The note's `ts` is produced by the script's clock at the moment of the call.

    Two independent readings: the entry carries whatever `tasks.now` returns
    when `annotate` runs, and with the real clock it lands inside a window
    measured around the call. A hardcoded literal fails both.
    """
    sentinel = "2030-04-05T06:07:08Z"
    with fixture_tree() as tree:
        path = note_fixture(tree, "ready", [])
        real_now = tasks.now
        try:
            tasks.now = lambda: sentinel
            with contextlib.redirect_stdout(io.StringIO()):
                tasks.annotate("T-996", "planner", "from the sentinel", tree)
        finally:
            tasks.now = real_now
        from_clock = json.loads(path.read_text(encoding="utf-8"))["log"][-1]

        before = tasks.now()
        with contextlib.redirect_stdout(io.StringIO()):
            tasks.annotate("T-996", "planner", "from the real clock", tree)
        after = tasks.now()
        live = json.loads(path.read_text(encoding="utf-8"))["log"][-1]

    check(
        "a note timestamp comes from the script",
        from_clock["ts"] == sentinel and before <= live["ts"] <= after,
        f"sentinel={from_clock['ts']} live={live['ts']} window={before}..{after}",
    )


def test_a_caller_cannot_supply_a_note_timestamp():
    """No value the caller controls can become the new entry's `ts`.

    `annotate` takes the agent, the note text and the task id from the caller,
    and reads a file whose prior log the caller may also have written. Each of
    those carries a forged timestamp here, in several markup shapes so the test
    does not describe one particular smuggling syntax. With the clock pinned,
    the only accepted reading is exact equality with what the clock returned:
    any route from caller data into `ts` moves it off that value.
    """
    sentinel = "2031-02-03T04:05:06Z"
    forged = "1970-01-01T00:00:00Z"
    planted = [
        f"@{forged} note",
        f"{forged} note",
        f"ts={forged}",
        f'{{"ts": "{forged}"}}',
        f"note\n{forged}",
        forged,
    ]
    prior = [
        {"ts": forged, "agent": "planner", "action": "created", "note": forged},
        {"ts": forged, "agent": "planner", "action": "note", "note": "x"},
    ]
    observed = []
    with fixture_tree() as tree:
        path = note_fixture(tree, "ready", list(prior))
        real_now = tasks.now
        try:
            tasks.now = lambda: sentinel
            for note in planted:
                with contextlib.redirect_stdout(io.StringIO()):
                    tasks.annotate("T-996", "planner", note, tree)
                log = json.loads(path.read_text(encoding="utf-8"))["log"]
                observed.append(log[-1]["ts"])
        finally:
            tasks.now = real_now
        untouched = json.loads(path.read_text(encoding="utf-8"))["log"][: len(prior)]

    check(
        "a caller cannot supply a note timestamp",
        observed == [sentinel] * len(planted) and untouched == prior,
        f"observed={observed} expected={sentinel}",
    )

def record_clock(calls: list):
    """A clock that answers differently every call and remembers each answer.

    A fixed sentinel cannot tell a timestamp that came from the clock apart
    from one a note smuggled in that happens to equal it. A changing value,
    compared against what this call returned, can.
    """
    def clock():
        calls.append(f"20{30 + len(calls):02d}-01-02T03:04:05Z")
        return calls[-1]

    return clock


def annotate_with_recorded_clock(tree: Path, notes: list) -> list:
    """`(written ts, what the clock returned)` for each note, in order."""
    path = note_fixture(tree, "ready", [])
    calls, observed = [], []
    real_now = tasks.now
    try:
        tasks.now = record_clock(calls)
        for note in notes:
            before = len(calls)
            with contextlib.redirect_stdout(io.StringIO()):
                tasks.annotate("T-996", "planner", note, tree)
            written = json.loads(path.read_text(encoding="utf-8"))["log"][-1]["ts"]
            observed.append((written, calls[before:]))
    finally:
        tasks.now = real_now
    return observed


def test_a_note_timestamp_is_what_the_clock_returned():
    """`ts` is the value the clock produced on that very call.

    Asserted at the call site rather than by checking what the note did not
    contain: a corpus of note shapes only ever rules out the shapes it lists,
    while an identity against the recorded return value holds for any content.
    """
    notes = ["ordinary", "x" * 500, "\n\t", "null", "{}", "0"]
    with fixture_tree() as tree:
        observed = annotate_with_recorded_clock(tree, notes)

    check(
        "a note timestamp is what the clock returned",
        all(len(returns) == 1 and written == returns[0] for written, returns in observed),
        f"observed={observed}",
    )


def test_an_encoded_date_in_a_note_cannot_reach_the_timestamp():
    """A date the note carries in disguise is still not the clock's answer.

    Exact equality against a literal only bites on the literal; these notes
    encode a timestamp so no comparison with a note substring would catch
    them. The reading is the same one as above, so it holds whatever the
    encoding.
    """
    forged = "1970-01-01T00:00:00Z"
    disguised = [
        base64.b64encode(forged.encode()).decode(),
        forged[::-1],
        forged.encode().hex(),
        "0",
        str(int(datetime(1970, 1, 1, tzinfo=timezone.utc).timestamp())),
        json.dumps({"ts": base64.b64encode(forged.encode()).decode()}),
    ]
    with fixture_tree() as tree:
        observed = annotate_with_recorded_clock(tree, disguised)

    check(
        "an encoded date in a note cannot reach the timestamp",
        all(
            len(returns) == 1 and written == returns[0] and forged not in written
            for written, returns in observed
        ),
        f"observed={observed}",
    )


def test_an_unknown_agent_is_rejected():
    """An agent outside AGENTS aborts instead of being recorded as the author.

    A note exists to attribute a change, so an unrecognised author must stop
    the write rather than land in the log unchallenged.
    """
    with fixture_tree() as tree:
        path = note_fixture(tree, "ready", [])
        err = io.StringIO()
        code = None
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                with contextlib.redirect_stderr(err):
                    tasks.annotate("T-996", "ghost", "unattributable", tree)
        except SystemExit as e:
            code = e.code
        log = json.loads(path.read_text(encoding="utf-8"))["log"]
    check(
        "an unknown agent is rejected",
        code not in (None, 0) and log == [] and "ghost" in err.getvalue(),
        f"code={code} log={log} stderr={err.getvalue().strip()}",
    )


def test_a_dependency_in_review_does_not_block():
    """`done` arrives only when a human merges, so `review` cannot be a wall.

    A parent in `review` has its work in the same tree as the dependent, which
    is weaker than verified. The validator therefore lets the dependent run and
    says why, so the looser of the two routes is never taken silently.
    """
    def validate(parent_state):
        parent = fixture_task("T-900")
        child = fixture_task("T-901", depends_on=["T-900"])
        with fixture_tree() as tree:
            write_task(tree, parent_state, parent)
            write_task(tree, "in-progress", child)
            return validate_tree(tree)

    rc, out = validate("review")
    check(
        "a dependency in review does not block a dependent task",
        rc == 0 and "T-900 is in review, not done" in out,
        f"rc={rc} out={out.strip()[:200]}",
    )

    rc, out = validate("done")
    check(
        "a dependency in done is accepted without the looser notice",
        rc == 0 and "not done" not in out,
        f"rc={rc} out={out.strip()[:200]}",
    )

    for parent_state in ("backlog", "ready"):
        rc, out = validate(parent_state)
        check(
            f"a dependency not yet started still blocks ({parent_state})"
            if parent_state == "ready"
            else "a dependency not yet started still blocks",
            rc != 0 and "T-901.json: is in in-progress but T-900 is not in done" in out,
            f"rc={rc} out={out.strip()[:200]}",
        )


@contextlib.contextmanager
def fixture_repo():
    """A throwaway git repository carrying a copy of the harness.

    Cross-branch checks read git, so they cannot be exercised against a bare
    directory. They are not exercised against this repository either: its
    branches change under the agents working in it, which would decide whether
    these tests pass.
    """
    with tempfile.TemporaryDirectory() as tmp:
        repo = Path(tmp) / "repo"
        (repo / "scripts").mkdir(parents=True)
        for name in ("tasks.py",):
            (repo / "scripts" / name).write_text(
                (ROOT / "scripts" / name).read_text(encoding="utf-8"),
                encoding="utf-8",
            )
        for state in tasks.STATES:
            d = repo / LIVE_TREE / state
            d.mkdir(parents=True)
            (d / ".gitkeep").write_text("", encoding="utf-8")
        run_git(repo, "init", "-q", "-b", "main")
        run_git(repo, "config", "user.email", "fixture@example.invalid")
        run_git(repo, "config", "user.name", "fixture")
        commit(repo, "base")
        yield repo


def run_git(repo: Path, *args) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["git", "-C", str(repo), *args], capture_output=True, text=True, check=True
    )


def commit(repo: Path, message: str):
    run_git(repo, "add", "-A")
    run_git(repo, "commit", "-q", "-m", message)


def put(repo: Path, state: str, task: dict):
    path = repo / LIVE_TREE / state / f"{task['id']}.json"
    path.write_text(
        json.dumps(task, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    return path


def harness(repo: Path, *args) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["python3", "scripts/tasks.py", *args],
        capture_output=True,
        text=True,
        cwd=repo,
    )


def test_next_task_sees_ids_taken_on_another_branch():
    """An id used on a branch that is not checked out is still used.

    The working tree is one branch's view of the board. Handing out an id a
    sibling branch already spent produces two different tasks sharing an id
    once both merge, and ADR 0006 rests on the file being the record.
    """
    with fixture_repo() as repo:
        run_git(repo, "checkout", "-q", "-b", "sibling")
        put(repo, "backlog", fixture_task("T-020"))
        commit(repo, "sibling takes T-020")
        run_git(repo, "checkout", "-q", "main")
        put(repo, "backlog", fixture_task("T-005"))
        commit(repo, "main takes T-005")

        r = harness(repo, "next-task")
        in_tree_only = [p.stem for p in (repo / LIVE_TREE / "backlog").glob("T-*.json")]

    check(
        "next-task skips an id taken on another branch",
        r.stdout.strip() == "T-021",
        f"got {r.stdout.strip()!r} with {sorted(in_tree_only)} in the tree",
    )


def test_an_id_reused_on_another_branch_is_reported():
    """One id, two tasks, two branches: the validator has to say so.

    A branch merely carrying an older copy of the same task is not a conflict,
    so the comparison is against the version both branches started from.
    """
    with fixture_repo() as repo:
        put(repo, "backlog", fixture_task("T-030", title="the common version"))
        commit(repo, "T-030 created")
        run_git(repo, "checkout", "-q", "-b", "sibling")
        put(repo, "backlog", fixture_task("T-030", title="something else entirely"))
        commit(repo, "sibling rewrites T-030")
        run_git(repo, "checkout", "-q", "main")

        untouched = harness(repo, "validate")

        put(repo, "backlog", fixture_task("T-030", title="and a third thing"))
        commit(repo, "main rewrites T-030 too")
        diverged = harness(repo, "validate")

    check(
        "an id reused on another branch is reported",
        diverged.returncode != 0
        and "T-030.json that diverged" in diverged.stdout
        and untouched.returncode == 0,
        f"diverged rc={diverged.returncode} untouched rc={untouched.returncode} "
        f"out={diverged.stdout.strip()[:200]}",
    )


def move(repo: Path, task: dict, source: str, target: str, note: str) -> dict:
    (repo / LIVE_TREE / source / f"{task['id']}.json").unlink()
    moved = dict(task, log=task["log"] + [
        {"ts": "2026-09-10T12:00:00Z", "agent": "planner", "action": "note", "note": note}
    ])
    put(repo, target, moved)
    return moved


def copied_task_fixture_without_base(repo: Path) -> dict:
    """The same task committed separately on main and on 'sibling' after they forked.

    A branch rebuilt from main's commits for a pull request carries main's task
    files byte for byte, while its merge base with main predates them.
    """
    copy = fixture_task("T-041", title="the copied task")
    run_git(repo, "checkout", "-q", "-b", "sibling")
    put(repo, "ready", copy)
    commit(repo, "sibling copies T-041")
    run_git(repo, "checkout", "-q", "main")
    put(repo, "ready", copy)
    commit(repo, "main holds T-041")
    return copy


def test_a_copied_task_moved_on_main_is_not_reported():
    with fixture_repo() as repo:
        copy = copied_task_fixture_without_base(repo)
        move(repo, copy, "ready", "in-progress", "main moves it")
        commit(repo, "main moves T-041")
        r = harness(repo, "validate")

    check(
        "a task copied to another branch and moved on main is not reported",
        r.returncode == 0,
        f"rc={r.returncode} out={r.stdout.strip()[:200]}",
    )


def test_a_copied_task_moved_on_the_branch_is_not_reported():
    with fixture_repo() as repo:
        copy = copied_task_fixture_without_base(repo)
        run_git(repo, "checkout", "-q", "sibling")
        move(repo, copy, "ready", "in-progress", "the branch moves it")
        commit(repo, "sibling moves T-041")
        run_git(repo, "checkout", "-q", "main")
        r = harness(repo, "validate")

    check(
        "a task copied to another branch and moved there is not reported",
        r.returncode == 0,
        f"rc={r.returncode} out={r.stdout.strip()[:200]}",
    )


def test_a_copied_task_moved_on_both_branches_is_reported():
    with fixture_repo() as repo:
        copy = copied_task_fixture_without_base(repo)
        run_git(repo, "checkout", "-q", "sibling")
        move(repo, copy, "ready", "in-progress", "the branch moves it")
        commit(repo, "sibling moves T-041")
        run_git(repo, "checkout", "-q", "main")
        untouched = harness(repo, "validate")
        move(repo, copy, "ready", "blocked", "main moves it elsewhere")
        commit(repo, "main moves T-041 too")
        diverged = harness(repo, "validate")

    check(
        "a copied task moved on both branches is still reported",
        diverged.returncode != 0
        and "T-041.json that diverged" in diverged.stdout
        and untouched.returncode == 0,
        f"diverged rc={diverged.returncode} untouched rc={untouched.returncode} "
        f"out={diverged.stdout.strip()[:200]}",
    )


def test_two_tasks_added_under_one_id_after_the_merge_base_are_reported():
    with fixture_repo() as repo:
        run_git(repo, "checkout", "-q", "-b", "sibling")
        put(repo, "backlog", fixture_task("T-050", title="the sibling's task"))
        commit(repo, "sibling takes T-050")
        run_git(repo, "checkout", "-q", "main")
        put(repo, "backlog", fixture_task("T-050", title="main's task"))
        commit(repo, "main takes T-050")
        r = harness(repo, "validate")

    check(
        "two tasks added under one id after the merge base are reported",
        r.returncode != 0 and "T-050.json that diverged" in r.stdout,
        f"rc={r.returncode} out={r.stdout.strip()[:200]}",
    )


def test_a_copied_task_whose_content_a_merge_produced_is_not_reported():
    """The content 'sibling' copied exists on main only as a merge resolution."""
    with fixture_repo() as repo:
        run_git(repo, "branch", "sibling")
        run_git(repo, "checkout", "-q", "-b", "side")
        put(repo, "ready", fixture_task("T-060", title="the side branch's version"))
        commit(repo, "side takes T-060")
        run_git(repo, "checkout", "-q", "main")
        put(repo, "ready", fixture_task("T-060", title="main's version"))
        commit(repo, "main takes T-060")
        merge = subprocess.run(
            ["git", "-C", str(repo), "merge", "-q", "--no-edit", "side"],
            capture_output=True, text=True,
        )
        resolved = put(repo, "ready", fixture_task("T-060", title="the resolution"))
        commit(repo, "merge side, resolving T-060")
        run_git(repo, "checkout", "-q", "sibling")
        put(repo, "ready", fixture_task("T-060", title="the resolution"))
        commit(repo, "sibling copies the resolved T-060")
        run_git(repo, "checkout", "-q", "main")
        merged = json.loads(resolved.read_text(encoding="utf-8"))
        move(repo, merged, "ready", "in-progress", "main moves it")
        commit(repo, "main moves T-060")
        r = harness(repo, "validate")

    check(
        "a copied task whose content a merge produced is not reported",
        merge.returncode != 0 and r.returncode == 0,
        f"merge rc={merge.returncode} rc={r.returncode} out={r.stdout.strip()[:200]}",
    )


def test_a_task_copied_in_backlog_and_moved_on_main_is_not_reported():
    with fixture_repo() as repo:
        copy = fixture_task("T-065", title="the copied backlog task")
        run_git(repo, "checkout", "-q", "-b", "sibling")
        put(repo, "backlog", copy)
        commit(repo, "sibling copies T-065")
        run_git(repo, "checkout", "-q", "main")
        put(repo, "backlog", copy)
        commit(repo, "main holds T-065")
        move(repo, copy, "backlog", "ready", "main readies it")
        commit(repo, "main moves T-065")
        r = harness(repo, "validate")

    check(
        "a task copied in backlog and moved on main is not reported",
        r.returncode == 0,
        f"rc={r.returncode} out={r.stdout.strip()[:200]}",
    )


def test_an_id_deleted_before_the_merge_base_and_taken_again_is_reported():
    """A content the id had before the merge base is not a shared version."""
    with fixture_repo() as repo:
        old = fixture_task("T-070", title="a task later withdrawn")
        path = put(repo, "backlog", old)
        commit(repo, "T-070 created")
        path.unlink()
        commit(repo, "T-070 withdrawn")
        run_git(repo, "checkout", "-q", "-b", "sibling")
        put(repo, "backlog", fixture_task("T-070", title="a different task"))
        commit(repo, "sibling takes T-070")
        run_git(repo, "checkout", "-q", "main")
        put(repo, "backlog", old)
        commit(repo, "main restores T-070")
        r = harness(repo, "validate")

    check(
        "an id deleted before the merge base and taken again on both sides is reported",
        r.returncode != 0 and "T-070.json that diverged" in r.stdout,
        f"rc={r.returncode} out={r.stdout.strip()[:200]}",
    )


def verify_fixture(tree: Path, manual: dict) -> str:
    """Runs `cmd_verify` on a task with one passing and one manual criterion."""
    write_task(
        tree,
        "review",
        {
            "id": "T-995",
            "title": "Verify fixture",
            "why": "fixture",
            "scope": {"in": ["fixture"], "out": []},
            "dod": [
                {"check": "always passes", "verify": "true"},
                dict(manual, check="the owner judges it", verify="manual"),
            ],
            "manual_check": [{"step": "make board", "expect": "T-995 listed"}],
            "log": [],
        },
    )
    output = io.StringIO()
    try:
        with contextlib.redirect_stdout(output):
            tasks.cmd_verify("T-995", tree)
    except SystemExit:
        pass
    return output.getvalue()


def test_verify_shows_a_resolved_manual_criterion_as_resolved():
    resolved_by = {
        "who": "owner",
        "ts": "2026-11-28T13:31:15Z",
        "why": "read the passage and agreed",
    }
    with fixture_tree() as tree:
        out = verify_fixture(tree, {"resolved_by": resolved_by})
    lines = out.splitlines()
    check(
        "verify shows a resolved manual criterion as resolved by the owner",
        "MANUAL - resolved by owner at 2026-11-28T13:31:15Z" in out
        and "  1 pass \u00b7 0 fail \u00b7 0 manual \u00b7 1 resolved by the owner" in lines
        and "requires human judgement" not in out
        and "Awaiting human judgement" not in out,
        out.strip()[-300:],
    )


def test_verify_still_shows_an_unresolved_manual_criterion_as_awaiting():
    with fixture_tree() as tree:
        out = verify_fixture(tree, {})
    lines = out.splitlines()
    check(
        "verify still shows an unresolved manual criterion as awaiting the owner",
        "MANUAL - requires human judgement" in out
        and "  1 pass \u00b7 0 fail \u00b7 1 manual" in lines
        and "Awaiting human judgement:" in out,
        out.strip()[-300:],
    )


def test_only_the_live_tree_test_reads_the_live_tree():
    reaching = _functions_reaching_the_live_tree(Path(__file__).resolve())
    check(
        "only the live-tree test reads the live tree",
        reaching == {"test_the_repo_tasks_are_valid"},
        f"reaching={sorted(reaching)}",
    )


def test_the_repo_tasks_are_valid():
    """The repo must always be green: it is the quality gate.

    This one reads the live tree on purpose: its subject IS `docs/tasks/`.
    """
    output = io.StringIO()
    code = 0
    try:
        with contextlib.redirect_stdout(output):
            tasks.cmd_validate()
    except SystemExit as e:
        code = e.code or 0
    check(
        "the repo tasks validate",
        code == 0,
        output.getvalue().strip()[:300],
    )


if __name__ == "__main__":
    print("\nGeneric command detection")
    test_detects_generic_commands()
    test_accepts_commands_that_name_one_test()

    print("\nAliases and normalisation")
    test_aliases_recognise_the_same_command_in_disguise()
    test_normalises_whitespace()

    print("\nChronological order of the log")
    test_a_new_entry_with_a_made_up_date_blocks()

    print("\nDuplicates in the DoD")
    test_an_exact_duplicate_is_detected_even_when_not_generic()

    print("\nProse-satisfiable greps")
    test_a_prose_satisfiable_grep_is_rejected()

    print("\nManual verification")
    test_manual_check_is_required_but_does_not_break_closed_tasks()

    print("\nSame-state notes")
    test_a_note_is_appended_without_changing_state()
    test_a_note_never_rewrites_an_earlier_entry()
    test_a_note_timestamp_comes_from_the_script()
    test_a_caller_cannot_supply_a_note_timestamp()
    test_a_note_timestamp_is_what_the_clock_returned()
    test_an_encoded_date_in_a_note_cannot_reach_the_timestamp()
    test_an_unknown_agent_is_rejected()

    print("\nDesign field (ADR 0026)")
    test_an_open_frontend_task_without_a_design_blocks()
    test_a_design_naming_an_unknown_artboard_blocks()
    test_a_design_naming_an_unknown_token_blocks()
    test_a_design_gap_citing_no_open_question_blocks()
    test_a_design_with_no_board_and_no_reason_blocks()
    test_a_design_board_that_is_not_a_string_blocks()
    test_a_design_token_that_is_not_a_string_blocks()
    test_a_design_gap_question_that_is_not_a_string_blocks()
    test_a_well_formed_design_and_the_exempt_tasks_raise_nothing()

    print("\nDependencies")
    test_a_dependency_in_review_does_not_block()

    print("\nCross-branch ids")
    test_next_task_sees_ids_taken_on_another_branch()
    test_an_id_reused_on_another_branch_is_reported()
    test_a_copied_task_moved_on_main_is_not_reported()
    test_a_copied_task_moved_on_the_branch_is_not_reported()
    test_a_copied_task_moved_on_both_branches_is_reported()
    test_two_tasks_added_under_one_id_after_the_merge_base_are_reported()
    test_a_copied_task_whose_content_a_merge_produced_is_not_reported()
    test_a_task_copied_in_backlog_and_moved_on_main_is_not_reported()
    test_an_id_deleted_before_the_merge_base_and_taken_again_is_reported()

    print("\nVerify output")
    test_verify_shows_a_resolved_manual_criterion_as_resolved()
    test_verify_still_shows_an_unresolved_manual_criterion_as_awaiting()

    print("\nFixture isolation")
    test_concurrent_validation_does_not_interfere()
    test_only_the_live_tree_test_reads_the_live_tree()

    print("\nRepository tasks")
    test_the_repo_tasks_are_valid()

    print()
    if failures:
        print(f"{len(failures)} failures: {', '.join(failures)}")
        sys.exit(1)
    print("all green")
