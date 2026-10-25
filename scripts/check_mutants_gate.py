#!/usr/bin/env python3
"""The enforced mutation gate over the engine crates (ADR 0020, rule 2).

Fails when a surviving mutant of `crates/core` or `crates/store` is absent
from `docs/mutants-accepted.txt`, and names the offenders by file, line and
mutation text.

Three things it deliberately does not do, each because of a way such a gate
can exist and prove nothing:

* It never compares raw files or line order. `missed.txt` is written in
  completion order under parallel jobs, so its line order moves between runs
  on one idle machine while the survivor set stays fixed. The comparison is
  between SETS of mutant lines.
* It never derives its expectation from the output it is judging. The total
  number of survivors each crate must produce is `EXPECTED_SURVIVORS` below,
  a literal in the repository, so a truncated, partial or stale run fails
  instead of reporting a smaller obligation as success.
* It is never run against leftover output. `mutants-out/` is gitignored, so
  files already on disk may describe a tree nobody measured. `make
  mutants-gate` clears that directory and produces the run before calling
  this script, which is the only path that makes the output trustworthy.
"""
import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ACCEPTED = ROOT / "docs" / "mutants-accepted.txt"
MUTANTS_OUT = ROOT / "mutants-out"

# The reason is separated by " | ". The bare character is not enough: a
# mutation's own text can contain `||`, and splitting on the first `|` would
# silently truncate such a line into a mutant that matches nothing.
SEPARATOR = " | "

# The absolute anchor. Each engine crate must produce exactly this many
# surviving mutants. It is a literal rather than a count read from the run,
# because a guard that computes both sides of its comparison is defeated by
# degenerating both: emptying a crate's missed.txt would otherwise read as a
# smaller obligation met rather than as a broken run.
#
# Raising a number here is a deliberate act and belongs in the same change as
# the survivors it admits. Lowering one belongs with the tests that closed
# them.
EXPECTED_SURVIVORS = {
    "core": 9,
    "store": 8,
}


def accepted_mutants() -> set[str]:
    if not ACCEPTED.is_file():
        return set()
    found = set()
    for raw in ACCEPTED.read_text().splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        mutant = line.split(SEPARATOR, 1)[0].strip() if SEPARATOR in line else line.strip()
        if mutant:
            found.add(mutant)
    return found


def survivors(crate: str) -> set[str] | None:
    """The set of mutants that survived, or None if the crate was not run."""
    missed = MUTANTS_OUT / crate / "mutants.out" / "missed.txt"
    if not missed.is_file():
        return None
    return {ln.strip() for ln in missed.read_text().splitlines() if ln.strip()}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--crate",
        action="append",
        choices=sorted(EXPECTED_SURVIVORS),
        help="limit the gate to one engine crate (repeatable); default is all",
    )
    args = parser.parse_args()
    crates = args.crate or sorted(EXPECTED_SURVIVORS)

    accepted = accepted_mutants()
    failures: list[str] = []

    for crate in crates:
        expected = EXPECTED_SURVIVORS[crate]
        found = survivors(crate)

        if found is None:
            failures.append(
                f"[{crate}] no run output at "
                f"mutants-out/{crate}/mutants.out/missed.txt: the gate runs "
                f"cargo-mutants itself, so a missing file means the run did "
                f"not finish, not that nothing survived"
            )
            continue

        if len(found) != expected:
            failures.append(
                f"[{crate}] {len(found)} surviving mutant(s), and this gate is "
                f"anchored on exactly {expected}. A smaller number is not "
                f"progress until EXPECTED_SURVIVORS in "
                f"scripts/check_mutants_gate.py is lowered in the same change "
                f"as the tests that closed them; a larger one is new, "
                f"untriaged survivors."
            )

        unaccounted = sorted(found - accepted)
        for mutant in unaccounted:
            failures.append(
                f"[{crate}] surviving mutant not in "
                f"docs/mutants-accepted.txt: {mutant}"
            )

    if failures:
        for f in failures:
            print(f)
        print(
            f"\n{len(failures)} problem(s): close the survivor with a test, or "
            f"record it in docs/mutants-accepted.txt with a reason (ADR 0020)"
        )
        return 1

    total = sum(EXPECTED_SURVIVORS[c] for c in crates)
    print(
        f"mutation gate green over {', '.join('crates/' + c for c in crates)}: "
        f"every one of the {total} surviving mutants is accounted for"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
