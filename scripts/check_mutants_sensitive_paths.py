#!/usr/bin/env python3
"""The enumeration behind ADR 0020 rule 3 is the enforced list, and it is
bounded at both ends.

The owner's decision of 2026-10-25 (Q-029) keeps the list of security-relevant
paths in `scripts/check_mutants_accepted.py` rather than in the ADR, held by
this test. ADR 0020's prose states the rule; this states what the rule refuses
today.

Both directions are checked on purpose. A list that refuses nothing reads as
coverage while bounding nothing — a mutant sealing every vault under an
all-zero data key could be accepted with a one-word reason. A list that
refuses everything bounds nothing either, because the accepted file then has
no legitimate contents and the gate can only be kept green by deleting it.
Each case is written into its own temporary accepted file and judged alone.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHECKER = ROOT / "scripts" / "check_mutants_accepted.py"

HEADER = "# Surviving mutants the project accepts, one per line (ADR 0020).\n\n"

# Each must be refused: survival here means a security property is unheld.
# `random_id` and `decode_hex` are not survivors today; they are listed
# because this enumeration is the standing bound on what may ever be
# accepted, not a record of what survives now.
MUST_REFUSE = [
    (
        "the all-zero data key",
        "crates/store/src/vault.rs:78:9: replace DataKey::as_bytes -> "
        "&[u8; KEY_LEN] with Box::leak(Box::new([0; KEY_LEN]))",
    ),
    (
        "a data key read as a constant in the core bundle",
        "crates/core/src/bundle.rs:55:9: replace DataKey::as_bytes -> "
        "&[u8; KEY_LEN] with Box::leak(Box::new([0; KEY_LEN]))",
    ),
    (
        "the DataKey Debug redaction in the store, refused for the same "
        "reason as its twin in the core",
        "crates/store/src/vault.rs:90:9: replace <impl std::fmt::Debug for "
        "DataKey>::fmt -> std::fmt::Result with Ok(Default::default())",
    ),
    (
        "the DataKey Debug redaction in the core",
        "crates/core/src/bundle.rs:67:9: replace <impl std::fmt::Debug for "
        "DataKey>::fmt -> std::fmt::Result with Ok(Default::default())",
    ),
    (
        "secret reconstruction",
        "crates/core/src/recovery.rs:10:9: replace unlock -> "
        "Result<Vec<u8>, UnlockFailed> with Ok(vec![])",
    ),
    (
        "the threshold bound",
        "crates/core/src/threshold.rs:86:14: replace > with == in split",
    ),
    (
        "a commitment digest",
        "crates/core/src/integrity.rs:37:9: replace Digest32::as_bytes -> "
        "&[u8; COMMITMENT_LEN] with Box::leak(Box::new([0; COMMITMENT_LEN]))",
    ),
    (
        "key derivation",
        "crates/core/src/keys.rs:44:9: replace derive -> Result<VaultKey> "
        "with Ok(Default::default())",
    ),
    (
        "the destruction key's constant-time check",
        "crates/store/src/secret.rs:77:9: replace Verifier::matches -> bool "
        "with true",
    ),
    (
        "the generated alphabet",
        "crates/store/src/secret.rs:42:43: replace % with / in "
        "GeneratedSecret::generate",
    ),
    (
        "the vault id, which doubles as the address of the unlock page, so a "
        "constant makes every instance's address identical",
        "crates/store/src/vault.rs:153:9: replace random_id -> String with "
        'String::new()',
    ),
    (
        "the same vault id read as one fixed value",
        "crates/store/src/vault.rs:153:9: replace random_id -> String with "
        '"xyzzy".into()',
    ),
    (
        "the Argon2id salt parse",
        "crates/store/src/vault.rs:264:9: replace decode_hex -> "
        "Result<Vec<u8>> with Ok(vec![])",
    ),
    (
        "a condition inside the salt parse",
        "crates/store/src/vault.rs:265:8: replace ! with = in decode_hex",
    ),
]

# Each must still be accepted, or the list has widened into refusing
# everything and the rule it implements has stopped discriminating.
MUST_ALLOW = [
    (
        "an error rendered for a human",
        "crates/store/src/error.rs:28:9: replace <impl fmt::Display for "
        "Error>::fmt -> fmt::Result with Ok(Default::default())",
    ),
    (
        "the hyphen-placement condition, which cannot change the draw",
        "crates/store/src/secret.rs:39:27: replace % with / in "
        "GeneratedSecret::generate",
    ),
    (
        "document bookkeeping",
        "crates/core/src/bundle.rs:206:9: replace Bundle::remove -> bool "
        "with true",
    ),
]

REASON = "a reason that is present but says nothing"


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

    for what, mutant in MUST_REFUSE:
        run = judge(mutant)
        if run.returncode == 0:
            failures.append(
                f"{what} was accepted with a one-word reason and rc=0; "
                f"ADR 0020 rule 3 must refuse it: {mutant}"
            )
        elif "rule 3" not in run.stdout:
            failures.append(
                f"{what} was refused, but not as a rule 3 violation, so the "
                f"refusal may be for an unrelated reason:\n{run.stdout}"
            )

    for what, mutant in MUST_ALLOW:
        run = judge(mutant)
        if run.returncode != 0:
            failures.append(
                f"{what} was refused, so the enumeration has widened into "
                f"refusing everything and bounds nothing:\n{run.stdout}"
            )

    if failures:
        for f in failures:
            print(f)
        return 1

    print(
        f"ADR 0020 rule 3's enumeration refuses all {len(MUST_REFUSE)} "
        f"security-relevant mutants and still admits "
        f"{len(MUST_ALLOW)} benign ones"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
