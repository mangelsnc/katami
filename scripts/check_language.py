#!/usr/bin/env python3
"""Fails if Spanish text remains outside the append-only task logs (ADR 0010)."""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Words, not characters. A lone "ñ" or an inverted mark can be deliberate test
# data — `"A body with accents: ñ, á, 漢字"` is English prose exercising UTF-8 —
# so matching characters alone reports the fixture rather than the violation.
# Spanish prose is betrayed by its function words, which English does not share.
SPANISH = re.compile(
    r"(?<![\w-])(?:que|los|las|para|como|este|esta|esto|desde|cuando|"
    r"porque|sobre|entre|hacia|hasta|tarea|codigo|debe|cada|nada|solo|"
    r"aunque|mismo|misma|puede|hacer|tiene|siempre|una|por|del|"
    r"est[áa]|m[áa]s|pero|porque|cu[áa]l|qu[ée]|a[úu]n)(?![\w-])",
    re.IGNORECASE,
)

# Scoped, deliberate exception to ADR 0010, recorded in that ADR's amendment of
# 2026-11-07: a verbatim quotation of someone's words, inside a Markdown
# blockquote, is skipped. A decision record that paraphrases what the owner
# said is worth less than one that quotes them.
#
# The rule is NOT "a blockquote line". A whole document indented as a
# blockquote would then be invisible to this check. What is skipped is only the
# span between the double quotes of a quotation that OPENS on a blockquote
# line; Spanish outside those quotes -- including unquoted Spanish prose inside
# a blockquote -- is still reported. The span may run over several lines,
# because real quotations wrap, so the open/closed state carries between lines
# and is reset at the start of every file.
BLOCKQUOTE = re.compile(r"^\s{0,3}>")


def strip_quoted_speech(lines):
    """Blank out quoted spans opened on a blockquote line, keeping line numbers."""
    out = []
    in_quote = False
    for line in lines:
        is_bq = bool(BLOCKQUOTE.match(line))
        kept = []
        for part in re.split(r'(")', line):
            if part == '"':
                # A quotation may only OPEN on a blockquote line; it may close
                # anywhere, so a wrapped quotation keeps its exemption without
                # letting an ordinary paragraph claim one.
                if in_quote:
                    in_quote = False
                elif is_bq:
                    in_quote = True
                continue
            if not in_quote:
                kept.append(part)
        # An unterminated quotation does not run past its blockquote: a stray
        # double quote would otherwise silence the rest of the file.
        if in_quote and not is_bq:
            in_quote = False
        out.append("".join(kept))
    return out


SKIP_SUFFIXES = {".lock", ".json"}
# This file is skipped because its Spanish word list is data, not prose.
SKIP_NAMES = {"LICENSE", "check_language.py"}
SKIP_DIRS = {"docs/tasks"}
# Scoped, deliberate exception to ADR 0010. This one document is written in
# Spanish because its reader is the project owner, checking whether the project
# is what he believes it is. If it ever becomes part of the contest deliverable,
# an English edition must exist too (contest rule 3) and this entry stays as the
# record of why the Spanish one is allowed to remain.
SKIP_FILES = {
    "docs/guia-usuario.html",
    "docs/documentacion-tecnica.html",
    # The Spanish heir notice, duplicated so that a test can pin its wording
    # (ADR 0017 scopes the Spanish catalogue as message content, not code).
    # The exemption is this one fixture and not the test that reads it, so
    # Spanish anywhere in `crates/server/tests/activation.rs` still fails.
    "crates/server/tests/fixtures/es-notice.txt",
}


def tracked_files():
    out = subprocess.run(
        ["git", "-C", str(ROOT), "ls-files"], capture_output=True, text=True
    ).stdout
    return [line for line in out.splitlines() if line]


def main() -> int:
    offenders = {}

    for rel in tracked_files():
        path = ROOT / rel
        if path.suffix in SKIP_SUFFIXES or path.name in SKIP_NAMES:
            continue
        if any(rel.startswith(d) for d in SKIP_DIRS):
            continue
        if rel in SKIP_FILES:
            continue
        try:
            lines = path.read_text(encoding="utf-8").splitlines()
        except (UnicodeDecodeError, FileNotFoundError):
            continue

        scanned = strip_quoted_speech(lines) if path.suffix == ".md" else lines
        hits = [
            (n, lines[n - 1].strip()[:90])
            for n, line in enumerate(scanned, 1)
            if SPANISH.search(line)
        ]
        if hits:
            offenders[rel] = hits

    if not offenders:
        print("no Spanish text outside task logs")
        return 0

    total = sum(len(h) for h in offenders.values())
    print(f"Spanish text in {len(offenders)} file(s), {total} line(s):\n")
    for rel, hits in sorted(offenders.items(), key=lambda kv: -len(kv[1])):
        print(f"  {rel}  ({len(hits)})")
        for n, text in hits[:3]:
            print(f"    {n}: {text}")
        if len(hits) > 3:
            print(f"    ... {len(hits) - 3} more")
    return 1


if __name__ == "__main__":
    sys.exit(main())
