#!/usr/bin/env python3
"""A crate's survivors must belong to that crate.

`survivors(crate)` reads `mutants-out/<crate>/mutants.out/missed.txt` and, on
its own, would judge whatever it found there. Two checks follow it — the
count against an absolute anchor, and membership of the accepted set — and
neither looks at which crate a line names. A file under `core` holding
`store`'s survivors therefore passes whenever those two happen to line up,
and `core`'s own obligation is never checked at all.

`make mutants-gate` clears `mutants-out/` and produces the run itself, so
this is not a live decay path. It is the one place where the gate would trust
a directory name over the file's contents, and the cost of closing it is one
condition.

The swap below is built so it would otherwise pass: `store`'s survivors are
planted under `core` padded to `core`'s anchor from the accepted set, so the
count matches and every line is accepted. Only the crate check can refuse it.
Each case is planted in its own tree and judged alone.
"""
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from check_mutants_gate import EXPECTED_SURVIVORS, accepted_mutants  # noqa: E402


def accepted_by_crate() -> dict[str, list[str]]:
    per_crate: dict[str, list[str]] = {c: [] for c in EXPECTED_SURVIVORS}
    for mutant in sorted(accepted_mutants()):
        for crate in per_crate:
            if mutant.startswith(f"crates/{crate}/src/"):
                per_crate[crate].append(mutant)
    return per_crate


def run_gate(per_crate: dict[str, list[str]]) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory() as tmp:
        workdir = Path(tmp) / "tree"
        (workdir / "scripts").mkdir(parents=True)
        (workdir / "docs").mkdir(parents=True)
        shutil.copy(ROOT / "scripts" / "check_mutants_gate.py", workdir / "scripts")
        shutil.copy(ROOT / "docs" / "mutants-accepted.txt", workdir / "docs")
        for crate, mutants in per_crate.items():
            out = workdir / "mutants-out" / crate / "mutants.out"
            out.mkdir(parents=True, exist_ok=True)
            (out / "missed.txt").write_text("\n".join(mutants) + "\n")
        return subprocess.run(
            [sys.executable, str(workdir / "scripts" / "check_mutants_gate.py")],
            capture_output=True,
            text=True,
        )


def main() -> int:
    full = accepted_by_crate()
    for crate, expected in EXPECTED_SURVIVORS.items():
        if len(full[crate]) != expected:
            print(
                f"this probe needs a run whose survivors are exactly the "
                f"accepted set, and crates/{crate} has {len(full[crate])} "
                f"accepted line(s) against an anchor of {expected}. Reconcile "
                f"docs/mutants-accepted.txt with EXPECTED_SURVIVORS first."
            )
            return 1

    failures = []

    baseline = run_gate(dict(full))
    if baseline.returncode != 0:
        print(
            "the correctly placed run is not green, so nothing below would "
            f"mean anything:\n{baseline.stdout}{baseline.stderr}"
        )
        return 1

    crates = sorted(EXPECTED_SURVIVORS)
    for crate in crates:
        other = next(c for c in crates if c != crate)
        # The other crate's survivors, padded or trimmed to this crate's
        # anchor with its own accepted lines, so count and membership pass.
        anchor = EXPECTED_SURVIVORS[crate]
        planted = list(full[other])[:anchor]
        planted += full[crate][: anchor - len(planted)]
        if len(planted) != anchor or all(
            m.startswith(f"crates/{crate}/") for m in planted
        ):
            failures.append(
                f"the probe for crates/{crate} did not plant a foreign line "
                f"at the right count, so it would not test what it claims"
            )
            continue

        swapped = dict(full)
        swapped[crate] = planted
        run = run_gate(swapped)
        if run.returncode == 0:
            failures.append(
                f"crates/{crate}'s missed.txt was filled with crates/{other}'s "
                f"survivors and the gate stayed green: matching counts and "
                f"accepted-set membership are enough to pass, so the crate's "
                f"own obligation is never checked\n{run.stdout}"
            )
        elif f"crates/{crate}/" not in run.stdout:
            failures.append(
                f"the swap under crates/{crate} was refused without naming "
                f"the prefix the lines failed to carry, so the refusal may be "
                f"for an unrelated reason:\n{run.stdout}"
            )

    if failures:
        for f in failures:
            print(f)
        return 1

    print(
        f"the gate refuses a missed.txt whose lines do not name the crate it "
        f"was read from, for each of {', '.join('crates/' + c for c in crates)}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
