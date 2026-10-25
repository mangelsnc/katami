#!/usr/bin/env python3
"""The separator exemption cannot be inherited by whatever lands on line 39.

`check_mutants_accepted.py` exempts the hyphen-placement condition in
`GeneratedSecret::generate` from ADR 0020 rule 3, because that condition
cannot change the draw or the alphabet. The exemption is checked first and
returns before every other rule, so its reach is the whole of rule 3.

A line number is not a stable identity. Were the exemption keyed by the bare
`crates/store/src/secret.rs:39` prefix, any edit above that moved another
operation onto line 39 would hand it the exemption — including
`replace Verifier::matches -> bool with true`, which makes the destruction
key accept any input.

Keying on line plus the *shape* of the mutation is not enough either, and the
refusals below are chosen to prove it. `replace % with / in
GeneratedSecret::generate` is the hyphen placement at column 27 and the
collapse of the alphabet from 32 characters to 8 at column 43: identical text,
and only the position tells them apart. So the refusals are not confined to
mutations that look unlike a separator substitution — half of them are
operator substitutions inside `GeneratedSecret::generate` carrying line 39,
the one family the exemption admits, differing from an exempt mutant only in
operator or column.

Both halves are asserted, and that is the point: deleting the exemption would
satisfy the refusal alone while re-opening the seven survivors it covers.
Each case is written into its own temporary accepted file and judged on its
own, so no result can be produced by another case's failure.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHECKER = ROOT / "scripts" / "check_mutants_accepted.py"
ACCEPTED = ROOT / "docs" / "mutants-accepted.txt"

HEADER = "# Surviving mutants the project accepts, one per line (ADR 0020).\n\n"
REASON = "a reason that is present but says nothing"

LINE = "crates/store/src/secret.rs:39:"

# The seven operator substitutions in `GeneratedSecret::generate` that the
# exemption exists for. Held as literals rather than read from the accepted
# file: a guard that takes both sides from the artifact it judges is defeated
# by emptying the artifact.
MUST_ALLOW = [
    "crates/store/src/secret.rs:39:18: replace > with == in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:18: replace > with < in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:18: replace > with >= in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:22: replace && with || in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:27: replace % with / in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:27: replace % with + in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:35: replace == with != in GeneratedSecret::generate",
]

# Mutants that merely land on line 39. The first group is the destruction-gate
# bypass ADR 0020's context opens with, and inheritance through other
# sensitive operations of the file.
MUST_REFUSE = [
    "crates/store/src/secret.rs:39:9: replace Verifier::matches -> bool with true",
    "crates/store/src/secret.rs:39:9: replace Verifier::matches -> bool with false",
    "crates/store/src/secret.rs:39:21: replace ct_eq with ne in Verifier::matches",
    "crates/store/src/secret.rs:39:9: replace GeneratedSecret::generate -> Self "
    "with Default::default()",
]

# The family the exemption admits, which the group above never enters: operator
# substitutions inside `GeneratedSecret::generate` on line 39. Every one of
# these differs from an exempt mutant only in its operator or its column, so a
# guard keyed on line number and mutation shape accepts them all.
#
# The first is the alphabet collapse the entropy claim rests on, word for word
# the text of an exempt mutant and distinguished from it only by column: at 43
# it indexes `ALPHABET[*b as usize % ALPHABET.len()]` and the 35-character
# secret falls from 175 bits to 105 (T-043, criterion 14).
MUST_REFUSE += [
    "crates/store/src/secret.rs:39:43: replace % with / in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:43: replace % with + in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:27: replace % with * in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:27: replace % with - in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:18: replace > with != in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:22: replace && with && in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:19: replace > with == in GeneratedSecret::generate",
    "crates/store/src/secret.rs:39:35: replace == with >= in GeneratedSecret::generate",
]


def judge(mutant: str) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory() as tmp:
        accepted = Path(tmp) / "docs" / "mutants-accepted.txt"
        accepted.parent.mkdir(parents=True)
        accepted.write_text(f"{HEADER}{mutant} | {REASON}\n")
        scripts = Path(tmp) / "scripts"
        scripts.mkdir()
        (scripts / "check_mutants_accepted.py").write_bytes(CHECKER.read_bytes())
        return subprocess.run(
            [sys.executable, str(scripts / "check_mutants_accepted.py")],
            capture_output=True,
            text=True,
        )


def main() -> int:
    failures = []

    recorded = {
        line.split(" | ", 1)[0].strip()
        for line in ACCEPTED.read_text().splitlines()
        if line.strip().startswith(LINE)
    }
    missing = sorted(set(MUST_ALLOW) - recorded)
    if missing:
        failures.append(
            "the separator survivors this exemption exists for are no longer "
            "in docs/mutants-accepted.txt, so the allow half would prove "
            "nothing about the real run:\n  " + "\n  ".join(missing)
        )

    for mutant in MUST_ALLOW:
        run = judge(mutant)
        if run.returncode != 0:
            failures.append(
                f"a separator operator substitution was refused, so the "
                f"exemption no longer covers what it exists for:\n{mutant}\n"
                f"{run.stdout}"
            )

    for mutant in MUST_REFUSE:
        run = judge(mutant)
        if run.returncode == 0:
            failures.append(
                f"a mutant inherited the line-39 exemption and was accepted "
                f"with a one-word reason; only the seven enumerated separator "
                f"substitutions may be exempt, matched in full:\n{mutant}"
            )
        elif "rule 3" not in run.stdout:
            failures.append(
                f"that mutant was refused, but not as a rule 3 violation, so "
                f"the refusal may be for an unrelated reason:\n{mutant}\n"
                f"{run.stdout}"
            )

    if failures:
        for f in failures:
            print(f)
        return 1

    print(
        f"the line-39 exemption admits exactly what it enumerates: all "
        f"{len(MUST_ALLOW)} separator substitutions pass and all "
        f"{len(MUST_REFUSE)} other mutants on that line are refused, "
        f"operator substitutions in GeneratedSecret::generate among them"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
