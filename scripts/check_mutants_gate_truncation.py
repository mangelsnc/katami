#!/usr/bin/env python3
"""The gate is anchored on an absolute count, not on the run it is judging.

A guard that derives its expectation from the same output it checks is
defeated by degenerating both sides: emptying a crate's `missed.txt` would
read as a smaller obligation met rather than as a broken run. That is not
hypothetical — the report checker this gate sits beside reports `rc=0` and a
smaller total under exactly that mutation.

Each case below is planted and judged in its own tree, so a result cannot be
produced for the wrong reason.
"""
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from check_mutants_gate import EXPECTED_SURVIVORS, accepted_mutants  # noqa: E402


def by_crate() -> dict[str, list[str]]:
    per_crate: dict[str, list[str]] = {c: [] for c in EXPECTED_SURVIVORS}
    for mutant in sorted(accepted_mutants()):
        for crate in per_crate:
            if mutant.startswith(f"crates/{crate}/src/"):
                per_crate[crate].append(mutant)
    return per_crate


def run_gate(per_crate: dict[str, list[str] | None]) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory() as tmp:
        workdir = Path(tmp) / "tree"
        (workdir / "scripts").mkdir(parents=True)
        (workdir / "docs").mkdir(parents=True)
        shutil.copy(ROOT / "scripts" / "check_mutants_gate.py", workdir / "scripts")
        shutil.copy(ROOT / "docs" / "mutants-accepted.txt", workdir / "docs")
        for crate, mutants in per_crate.items():
            if mutants is None:
                continue
            out = workdir / "mutants-out" / crate / "mutants.out"
            out.mkdir(parents=True, exist_ok=True)
            (out / "missed.txt").write_text(
                ("\n".join(mutants) + "\n") if mutants else ""
            )
        return subprocess.run(
            [sys.executable, str(workdir / "scripts" / "check_mutants_gate.py")],
            capture_output=True,
            text=True,
        )


def main() -> int:
    full = by_crate()
    failures = []

    baseline = run_gate(dict(full))
    if baseline.returncode != 0:
        print(
            "the complete planted run is not green, so nothing below would "
            f"mean anything:\n{baseline.stdout}{baseline.stderr}"
        )
        return 1

    for crate in EXPECTED_SURVIVORS:
        emptied = dict(full)
        emptied[crate] = []
        run = run_gate(emptied)
        if run.returncode == 0:
            failures.append(
                f"emptying crates/{crate}'s missed.txt left the gate green: "
                f"the anchor is being derived from the output it judges\n"
                f"{run.stdout}"
            )
        elif str(EXPECTED_SURVIVORS[crate]) not in run.stdout:
            failures.append(
                f"emptying crates/{crate}'s missed.txt failed without naming "
                f"the {EXPECTED_SURVIVORS[crate]} survivors it expected:\n{run.stdout}"
            )

        missing = dict(full)
        missing[crate] = None
        run = run_gate(missing)
        if run.returncode == 0:
            failures.append(
                f"a run with no missed.txt for crates/{crate} left the gate "
                f"green: an absent file must not read as nothing survived\n"
                f"{run.stdout}"
            )

        short = dict(full)
        short[crate] = full[crate][:-1]
        run = run_gate(short)
        if run.returncode == 0:
            failures.append(
                f"dropping one survivor from crates/{crate} left the gate "
                f"green: a partial run must fail\n{run.stdout}"
            )

    if failures:
        for f in failures:
            print(f)
        return 1

    print(
        "the gate is anchored on an absolute count: for each engine crate, an "
        "emptied, an absent and a short missed.txt each turn it red"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
