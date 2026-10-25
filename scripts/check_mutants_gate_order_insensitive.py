#!/usr/bin/env python3
"""The gate compares sets of mutants, never files or line order.

`missed.txt` and `unviable.txt` are written in completion order under
parallel jobs, so their line order moves between runs on one idle machine
while the survivor set stays fixed. A gate that diffed those files against a
stored baseline would go red on ordering alone, and the predictable response
to a gate that cries wolf is to stop running it.

This builds a synthetic run whose survivors are exactly the accepted set,
checks the gate is green, then reverses the line order of every `missed.txt`
and checks it is still green and says the same thing.
"""
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from check_mutants_gate import EXPECTED_SURVIVORS, accepted_mutants  # noqa: E402


def gate(workdir: Path) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(workdir / "scripts" / "check_mutants_gate.py")],
        capture_output=True,
        text=True,
    )


def plant(workdir: Path, per_crate: dict[str, list[str]], reverse: bool) -> None:
    for crate, mutants in per_crate.items():
        out = workdir / "mutants-out" / crate / "mutants.out"
        out.mkdir(parents=True, exist_ok=True)
        lines = list(reversed(mutants)) if reverse else list(mutants)
        (out / "missed.txt").write_text("\n".join(lines) + "\n")


def accepted_by_crate() -> dict[str, list[str]]:
    """The accepted set, grouped by crate, parsed by the gate's own reader."""
    per_crate: dict[str, list[str]] = {c: [] for c in EXPECTED_SURVIVORS}
    for mutant in sorted(accepted_mutants()):
        for crate in per_crate:
            if mutant.startswith(f"crates/{crate}/src/"):
                per_crate[crate].append(mutant)
    return per_crate


def main() -> int:
    per_crate = accepted_by_crate()
    for crate, expected in EXPECTED_SURVIVORS.items():
        if len(per_crate[crate]) != expected:
            print(
                f"this probe needs a run whose survivors are exactly the "
                f"accepted set, and crates/{crate} has {len(per_crate[crate])} "
                f"accepted line(s) against an anchor of {expected}. Reconcile "
                f"docs/mutants-accepted.txt with EXPECTED_SURVIVORS first."
            )
            return 1

    # Each ordering must be judged on its own: a probe that reused one tree
    # could report success for the wrong reason.
    results = {}
    for label, reverse in (("as written", False), ("reversed", True)):
        with tempfile.TemporaryDirectory() as tmp:
            workdir = Path(tmp) / "tree"
            (workdir / "scripts").mkdir(parents=True)
            (workdir / "docs").mkdir(parents=True)
            shutil.copy(
                ROOT / "scripts" / "check_mutants_gate.py", workdir / "scripts"
            )
            shutil.copy(
                ROOT / "docs" / "mutants-accepted.txt", workdir / "docs"
            )
            plant(workdir, per_crate, reverse)
            results[label] = gate(workdir)

    failures = []
    for label, run in results.items():
        if run.returncode != 0:
            failures.append(
                f"the gate is red with the survivors {label} "
                f"(rc={run.returncode}):\n{run.stdout}{run.stderr}"
            )

    if results["as written"].stdout != results["reversed"].stdout:
        failures.append(
            "the gate's output depends on the line order of missed.txt:\n"
            f"  as written: {results['as written'].stdout.strip()}\n"
            f"  reversed:   {results['reversed'].stdout.strip()}"
        )

    if failures:
        for f in failures:
            print(f)
        return 1

    total = sum(EXPECTED_SURVIVORS.values())
    print(
        f"the gate compares sets: reversing the line order of every "
        f"missed.txt ({total} survivors) leaves it green and its output "
        f"unchanged"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
