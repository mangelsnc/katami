#!/usr/bin/env python3
"""Enforces the format and the bound of docs/mutants-accepted.txt (ADR 0020).

Two of the ADR's three rules are mechanical and live here:

* rule 1 — a survivor is accepted only with a reason, so every non-comment
  line is `<mutant> | <why it is tolerable>`;
* rule 3 — no accepted survivor may sit in a security-relevant path, which is
  what keeps the file bounded rather than merely honest. Those are closed with
  a test or the gate stays red.

Rule 2 (the gate fails on a survivor absent from the file) belongs to
`make mutants-gate`, not to this format check.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ACCEPTED = ROOT / "docs" / "mutants-accepted.txt"

SEPARATOR = "|"

# A mutant as cargo-mutants names it: a path into an engine crate, a position,
# and the mutation's text.
MUTANT = re.compile(r"^crates/(core|store)/src/[\w/]+\.rs:\d+:\d+:\s*\S")

# ADR 0020 names these as the places an accepted survivor may never sit. The
# files are matched by path and the operations by the mutation's own text, so
# a sensitive mutation is refused wherever it is written.
SENSITIVE_FILES = {
    "crates/core/src/keys.rs": "key derivation and salt generation",
    "crates/core/src/integrity.rs": "constant-time digest comparison",
    "crates/core/src/threshold.rs": "threshold validation",
    "crates/store/src/secret.rs": "the destruction key's constant-time check",
}
SENSITIVE_TEXT = {
    "ct_eq": "constant-time comparison",
    "constant_time": "constant-time comparison",
    "subtle": "constant-time comparison",
    "aad": "associated data",
    "associated_data": "associated data",
    "salt": "salt generation",
    "derive": "key derivation",
    "argon2": "key derivation",
    "hkdf": "key derivation",
    "threshold": "threshold validation",
}


def sensitive(mutant: str) -> str | None:
    for path, why in SENSITIVE_FILES.items():
        if mutant.startswith(path):
            return why
    lowered = mutant.lower()
    for needle, why in SENSITIVE_TEXT.items():
        if needle in lowered:
            return why
    return None


def main() -> int:
    if not ACCEPTED.is_file():
        print(f"{ACCEPTED.relative_to(ROOT)} is missing")
        return 1

    failures = []

    for n, raw in enumerate(ACCEPTED.read_text().splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue

        if SEPARATOR not in line:
            failures.append(
                f"line {n}: no reason after '{SEPARATOR}'; "
                f"a survivor is accepted only with one (ADR 0020, rule 1): {line}"
            )
            continue

        mutant, reason = (part.strip() for part in line.split(SEPARATOR, 1))

        if not MUTANT.match(mutant):
            failures.append(
                f"line {n}: does not name a mutant of an engine crate "
                f"as 'crates/<core|store>/src/<file>.rs:<line>:<col>: <mutation>': {mutant}"
            )
        if not reason:
            failures.append(f"line {n}: the reason after '{SEPARATOR}' is empty: {line}")

        why = sensitive(mutant)
        if why is not None:
            failures.append(
                f"line {n}: {why} may never be an accepted survivor "
                f"(ADR 0020, rule 3): close it with a test instead: {mutant}"
            )

    if failures:
        for f in failures:
            print(f)
        print(f"\n{len(failures)} problem(s) in {ACCEPTED.relative_to(ROOT)}")
        return 1

    print(f"{ACCEPTED.relative_to(ROOT)} obeys ADR 0020's format and bound")
    return 0


if __name__ == "__main__":
    sys.exit(main())
