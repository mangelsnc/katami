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
key accept any input. That mutant cannot carry line 39 in today's source, so
this is a bound on what may be accepted later, not a live defect.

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

# Mutants that merely land on line 39. The first is the destruction-gate
# bypass ADR 0020's context opens with; the others are the same shape of
# inheritance through other sensitive operations of the file.
MUST_REFUSE = [
    "crates/store/src/secret.rs:39:9: replace Verifier::matches -> bool with true",
    "crates/store/src/secret.rs:39:9: replace Verifier::matches -> bool with false",
    "crates/store/src/secret.rs:39:21: replace ct_eq with ne in Verifier::matches",
    "crates/store/src/secret.rs:39:9: replace GeneratedSecret::generate -> Self "
    "with Default::default()",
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
                f"a mutant inherited the line-39 exemption on its line number "
                f"alone and was accepted with a one-word reason; the "
                f"exemption must be constrained by mutation text:\n{mutant}"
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
        f"the line-39 exemption is keyed by mutation text: all "
        f"{len(MUST_ALLOW)} separator substitutions pass and all "
        f"{len(MUST_REFUSE)} unrelated mutants on that line are refused"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
