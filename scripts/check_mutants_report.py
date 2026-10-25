#!/usr/bin/env python3
"""Fails if a surviving mutant of an engine crate carries no verdict (ADR 0020).

The run's own `missed.txt` is the authority on what survived. This reads the
files that are present and requires each survivor it names to appear in
docs/mutants-report.md on a line that also states a verdict, so the report
cannot drift behind the run that produced it.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPORT = ROOT / "docs" / "mutants-report.md"
MUTANTS_OUT = ROOT / "mutants-out"

# ADR 0020 admits exactly two verdicts, and a survivor listed without one is a
# survivor nobody judged.
VERDICT = re.compile(r"close with a test|accept, because \S")


def survivors() -> list[tuple[str, str]]:
    found = []
    for missed in sorted(MUTANTS_OUT.glob("*/mutants.out/missed.txt")):
        crate = missed.relative_to(MUTANTS_OUT).parts[0]
        for line in missed.read_text().splitlines():
            line = line.strip()
            if line:
                found.append((crate, line))
    return found


def main() -> int:
    if not REPORT.is_file():
        print(f"{REPORT.relative_to(ROOT)} is missing")
        return 1

    runs = sorted(MUTANTS_OUT.glob("*/mutants.out/missed.txt"))
    if not runs:
        print(
            "no mutation run output under mutants-out/*/mutants.out/missed.txt: "
            "run `make mutants` before checking its report"
        )
        return 1

    # A `|` inside a Markdown table cell has to be escaped, which would
    # otherwise make a correctly reported mutant look absent.
    report_lines = [ln.replace(r"\|", "|") for ln in REPORT.read_text().splitlines()]
    failures = []

    for crate, mutant in survivors():
        # The mutant's own text is the key: a report entry that does not quote
        # it is an entry about something else.
        matching = [ln for ln in report_lines if mutant in ln]
        if not matching:
            failures.append(f"[{crate}] survivor with no line in the report: {mutant}")
        elif not any(VERDICT.search(ln) for ln in matching):
            failures.append(
                f"[{crate}] survivor listed with no verdict "
                f"('close with a test' or 'accept, because ...'): {mutant}"
            )

    if failures:
        for f in failures:
            print(f)
        print(f"\n{len(failures)} surviving mutant(s) untriaged in {REPORT.relative_to(ROOT)}")
        return 1

    total = len(survivors())
    print(f"every surviving mutant carries a verdict ({total} checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
