#!/usr/bin/env python3
"""Tests for the task harness.

The validator is what holds the DoD discipline in place, so it needs tests of
its own: if it stopped detecting a defect, nobody would notice until a fragile
DoD passed review.

Run: python3 scripts/test_tasks.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import tasks  # noqa: E402

failures = []


def check(name: str, condition: bool, detail: str = ""):
    if condition:
        print(f"  OK   {name}")
    else:
        print(f"  FAIL {name}  {detail}")
        failures.append(name)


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
    import json
    import subprocess
    import os

    tmp = "docs/tasks/backlog/T-998.json"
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
        with open(tmp, "w", encoding="utf-8") as fh:
            json.dump(task, fh, indent=2, ensure_ascii=False)
        r = subprocess.run(
            ["python3", "scripts/tasks.py", "validate"], capture_output=True, text=True
        )
        detected = "T-998" in r.stdout
        check(f"duplicate: {name}", detected == must_fail)
    os.remove(tmp)


def test_a_new_entry_with_a_made_up_date_blocks():
    """The log is append-only, so an existing disorder cannot be corrected by
    editing. Appending an entry dated before the last one can be avoided, and
    that is why it blocks."""
    import json
    import subprocess
    import os

    tmp = "docs/tasks/backlog/T-997.json"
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
        with open(tmp, "w", encoding="utf-8") as fh:
            json.dump(base, fh, indent=2, ensure_ascii=False)
        r = subprocess.run(
            ["python3", "scripts/tasks.py", "validate"], capture_output=True, text=True
        )
        return r.returncode, r.stdout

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

    os.remove(tmp)


def test_manual_check_is_required_but_does_not_break_closed_tasks():
    """`manual_check` is required, yet adding a required field must not turn
    every already closed task into an error. On an open task a missing one
    blocks; on `done` it warns, like every other inherited defect."""
    import json
    import subprocess
    import os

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
        path = f"docs/tasks/{state}/T-996.json"
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(task(mc), fh, indent=2, ensure_ascii=False)
        r = subprocess.run(
            ["python3", "scripts/tasks.py", "validate"], capture_output=True, text=True
        )
        os.remove(path)
        return r.returncode, r.stdout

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
    import json
    import subprocess
    import os

    def validate(state, verify):
        path = f"docs/tasks/{state}/T-995.json"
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
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(task, fh, indent=2, ensure_ascii=False)
        r = subprocess.run(
            ["python3", "scripts/tasks.py", "validate"], capture_output=True, text=True
        )
        os.remove(path)
        return r.returncode, r.stdout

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


def test_the_repo_tasks_are_valid():
    """The repo must always be green: it is the quality gate."""
    import io
    import contextlib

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

    print("\nRepository tasks")
    test_the_repo_tasks_are_valid()

    print()
    if failures:
        print(f"{len(failures)} failures: {', '.join(failures)}")
        sys.exit(1)
    print("all green")
