#!/usr/bin/env python3
"""Enforces the format and the bound of docs/mutants-accepted.txt (ADR 0020).

Two of the ADR's three rules are mechanical and live here:

* rule 1 — a survivor is accepted only with a reason, so every non-comment
  line is `<mutant> | <why it is tolerable>`;
* rule 3 — no accepted survivor may sit in a security-relevant path, which is
  what keeps the file bounded rather than merely honest. Those are closed with
  a test or the gate stays red.

The enumeration below is the enforced list, not ADR 0020's prose (Q-029). It
is held by scripts/check_mutants_sensitive_paths.py, which requires both that
the sensitive operations are refused and that a benign path still passes: a
list that refuses everything bounds nothing.

Rule 2 (the gate fails on a survivor absent from the file) belongs to
`make mutants-gate`, not to this format check.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ACCEPTED = ROOT / "docs" / "mutants-accepted.txt"

# The reason is separated by " | ". The bare character is not enough: a
# mutation's own text can contain `||`, and splitting on the first `|` would
# truncate such a line into a mutant the format check then misjudges.
SEPARATOR = " | "

# A mutant as cargo-mutants names it: a path into an engine crate, a position,
# and the mutation's text.
MUTANT = re.compile(r"^crates/(core|store)/src/[\w/]+\.rs:\d+:\d+:\s*\S")

# ADR 0020 rule 3 names the places an accepted survivor may never sit. The
# rule is the governed thing; this enumeration is its implementation, held by
# scripts/check_mutants_sensitive_paths.py (T-043, Q-029).
#
# A whole file is refused where everything in it is security-relevant.
SENSITIVE_FILES = {
    "crates/core/src/keys.rs": "key derivation and salt generation",
    "crates/core/src/integrity.rs": "commitment digests and their constant-time comparison",
    "crates/core/src/threshold.rs": "threshold validation and share identity",
}

# Elsewhere the file also holds rendering and bookkeeping that carries no
# such property, so the refusal is per operation. A mutant is refused when it
# sits in one of these files AND names one of the symbols beside it: that is
# what lets the data key in `vault.rs` be closed by a test while the `Debug`
# redaction in the same file is judged separately.
#
# `random_id` and `decode_hex` are not survivors today. They are here because
# this enumeration is the standing bound on what may ever be accepted, and
# both carry a property that survival would unhold: `random_id` draws the
# 128-bit vault id that also serves as the address of the unlock page
# (vault.rs), so a constant makes every instance's address identical, and
# `decode_hex` parses the Argon2id salt out of the stored record.
SENSITIVE_SYMBOLS = {
    "crates/store/src/vault.rs": (
        (
            "as_bytes",
            "generate",
            "from_bytes",
            "wrap",
            "unwrap",
            "wrapping_key",
            "aad",
            "DataKey",
            "random_id",
            "decode_hex",
        ),
        "data-key handling, the vault id that addresses the unlock page, and the salt parse",
    ),
    "crates/core/src/bundle.rs": (
        ("as_bytes", "generate", "from_bytes", "seal", "DataKey", "Bundle::open ", "unseal"),
        "data-key handling",
    ),
    "crates/core/src/recovery.rs": (
        ("unlock", "share_from_text", "share_to_text", "combine", "reconstruct"),
        "secret reconstruction",
    ),
    "crates/store/src/secret.rs": (
        ("matches", "Verifier", "ct_eq", "ALPHABET", "GeneratedSecret::generate"),
        "the destruction key's constant-time check and the generated secret",
    ),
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
    "reconstruct": "secret reconstruction",
    "combine": "secret reconstruction",
}


# Within `GeneratedSecret::generate`, the hyphen-placement condition is the
# one part that carries no entropy: it decides where a separator falls in the
# rendered form and cannot change the draw or the alphabet. The index
# expression `ALPHABET[*b as usize % ALPHABET.len()]` on the following line is
# what the entropy claim rests on, and it stays refused.
#
# The exemption is an exact list of the seven mutants, position included, and
# nothing else is exempt. Neither the line number nor the shape of the
# mutation identifies the separator condition: `replace % with / in
# GeneratedSecret::generate` is the hyphen placement at column 27 and the
# collapse of the alphabet to eight characters at column 43, one string apart
# only by position. A pattern loose enough to admit the family would admit
# both, so the family is not described — it is enumerated.
#
# The cost is that any edit moving these seven lines makes the gate red
# instead of silently exempting whatever took their place, which is the
# direction a bound on acceptance should fail in.
# scripts/check_mutants_sensitive_line_drift.py holds both halves.
SEPARATOR_EXEMPT = frozenset(
    {
        "crates/store/src/secret.rs:39:18: replace > with == in GeneratedSecret::generate",
        "crates/store/src/secret.rs:39:18: replace > with < in GeneratedSecret::generate",
        "crates/store/src/secret.rs:39:18: replace > with >= in GeneratedSecret::generate",
        "crates/store/src/secret.rs:39:22: replace && with || in GeneratedSecret::generate",
        "crates/store/src/secret.rs:39:27: replace % with / in GeneratedSecret::generate",
        "crates/store/src/secret.rs:39:27: replace % with + in GeneratedSecret::generate",
        "crates/store/src/secret.rs:39:35: replace == with != in GeneratedSecret::generate",
    }
)


def sensitive(mutant: str) -> str | None:
    if " ".join(mutant.split()) in SEPARATOR_EXEMPT:
        return None
    for path, why in SENSITIVE_FILES.items():
        if mutant.startswith(path):
            return why
    for path, (symbols, why) in SENSITIVE_SYMBOLS.items():
        if mutant.startswith(path) and any(sym in mutant for sym in symbols):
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
