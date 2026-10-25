#!/usr/bin/env python3
"""`make check` must not reach `make mutants-gate` (ADR 0020's cadence).

A mutation run costs minutes per engine crate, so the gate is deliberately
outside the command run before every submission. Keeping it outside is a
property of the Makefile, and this is what holds it.

It is tested as REACHABILITY, not as spelling. `make -n check` prints the
recipe COMMANDS make would run and never the names of the targets it would
build, so the idiomatic insertion

    check: mutants-gate fmt-check ...

leaves no trace in that output while the gate genuinely runs on every
`make check`. Instead this walks make's own prerequisite database
(`make -pn`), takes the transitive closure of `check`, and fails if
`mutants-gate` appears anywhere in it — directly or through an intermediate
target.

A second, independent probe covers the other route in: a recipe under that
closure that invokes the gate by command rather than by dependency. The
expanded recipes of every target in the closure are searched for
`cargo mutants` and for `check_mutants_gate.py`.

Both targets are asserted to exist before anything is judged, so a renamed or
deleted `check` or `mutants-gate` fails loudly instead of passing vacuously.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

CHECK = "check"
GATE = "mutants-gate"

# A command that runs the gate itself, whatever the target is called.
GATE_COMMANDS = ("cargo mutants", "check_mutants_gate.py")

# A rule line in `make -p`'s database: `target: prereq prereq`. Pattern rules,
# suffix rules and variable assignments are excluded.
RULE = re.compile(r"^([A-Za-z0-9][\w./+-]*)\s*:(?!=)\s*(.*)$")


def database() -> str:
    run = subprocess.run(
        ["make", "-pn", CHECK],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if not run.stdout:
        raise SystemExit(f"`make -pn {CHECK}` produced no database:\n{run.stderr}")
    return run.stdout


def prerequisites(db: str) -> dict[str, list[str]]:
    graph: dict[str, list[str]] = {}
    for line in db.splitlines():
        if line.startswith(("\t", "#", " ")):
            continue
        match = RULE.match(line)
        if not match:
            continue
        target, prereqs = match.group(1), match.group(2)
        if target.startswith("."):
            continue
        graph.setdefault(target, [])
        graph[target].extend(prereqs.split())
    return graph


def closure(graph: dict[str, list[str]], start: str) -> list[str]:
    """Every target reachable from `start`, including `start`."""
    seen: list[str] = []
    stack = [start]
    while stack:
        target = stack.pop()
        if target in seen:
            continue
        seen.append(target)
        stack.extend(graph.get(target, []))
    return seen


def recipe(target: str) -> str:
    run = subprocess.run(
        ["make", "-n", target],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    return run.stdout + run.stderr


def main() -> int:
    db = database()
    graph = prerequisites(db)

    for target in (CHECK, GATE):
        if target not in graph:
            print(
                f"the Makefile has no `{target}` target, so this check would "
                f"pass without judging anything. Re-point it at the real "
                f"target names before trusting it."
            )
            return 1

    failures = []

    reachable = closure(graph, CHECK)
    if GATE in reachable:
        failures.append(
            f"`make {CHECK}` reaches `{GATE}` through its prerequisite graph: "
            f"{' -> '.join(path(graph, CHECK, GATE))}. ADR 0020 keeps the "
            f"mutation run out of the command run before every submission; a "
            f"prerequisite is invisible to `make -n` but runs all the same."
        )

    expanded = recipe(CHECK)
    for command in GATE_COMMANDS:
        if command in expanded:
            failures.append(
                f"`make -n {CHECK}` expands to a recipe that invokes the gate "
                f"by command (`{command}`), so the run happens even though no "
                f"target named `{GATE}` is a prerequisite."
            )

    if failures:
        for f in failures:
            print(f)
        return 1

    print(
        f"`make {CHECK}` does not reach `{GATE}`: it is absent from the "
        f"{len(reachable)}-target prerequisite closure and from the expanded "
        f"recipe (ADR 0020)"
    )
    return 0


def path(graph: dict[str, list[str]], start: str, goal: str) -> list[str]:
    """One route from `start` to `goal`, for a failure a reader can act on."""
    queue = [[start]]
    seen = {start}
    while queue:
        route = queue.pop(0)
        if route[-1] == goal:
            return route
        for nxt in graph.get(route[-1], []):
            if nxt not in seen:
                seen.add(nxt)
                queue.append(route + [nxt])
    return [start, goal]


if __name__ == "__main__":
    sys.exit(main())
