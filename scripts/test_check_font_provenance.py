#!/usr/bin/env python3
"""Tests for scripts/check_font_provenance.py (ADR 0026, section 5).

Upstream is simulated with file:// URLs, so these run offline; the real
download is exercised by `make check-font-provenance`.

Run: python3 scripts/test_check_font_provenance.py
"""
import hashlib
import json
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

CHECKER = Path(__file__).resolve().parent / "check_font_provenance.py"
MEMBER = "release/VAR/Roman.woff2"
OTHER_MEMBER = "release/VAR/Italic.woff2"

failures = []


def check(name: str, condition: bool, detail: str = ""):
    if condition:
        print(f"  OK   {name}")
    else:
        print(f"  FAIL {name}  {detail}")
        failures.append(name)


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tree(root: Path) -> dict:
    """An upstream and a vendored copy of one plain font and one archived font."""
    up = root / "upstream"
    up.mkdir()
    (up / "plain.woff2").write_bytes(b"plain font bytes")
    (up / "OFL.txt").write_bytes(b"plain licence\n")
    (up / "LICENSE.md").write_bytes(b"archived licence\n")
    with zipfile.ZipFile(up / "release.zip", "w") as archive:
        archive.writestr(MEMBER, b"archived roman bytes")
        archive.writestr(OTHER_MEMBER, b"archived italic bytes")

    vendored = root / "vendored"
    vendored.mkdir()
    (vendored / "Plain.woff2").write_bytes(b"plain font bytes")
    (vendored / "OFL-Plain.txt").write_bytes(b"plain licence\n")
    (vendored / "Archived.woff2").write_bytes(b"archived roman bytes")
    (vendored / "LICENSE-Archived.txt").write_bytes(b"archived licence\n")

    return {
        "fonts": {
            str(vendored / "Plain.woff2"): {
                "sha256": sha256(vendored / "Plain.woff2"),
                "source": (up / "plain.woff2").as_uri(),
                "licence": str(vendored / "OFL-Plain.txt"),
                "licence_source": (up / "OFL.txt").as_uri(),
            },
            str(vendored / "Archived.woff2"): {
                "sha256": sha256(vendored / "Archived.woff2"),
                "source": (up / "release.zip").as_uri(),
                "archive_sha256": sha256(up / "release.zip"),
                "member": MEMBER,
                "licence": str(vendored / "LICENSE-Archived.txt"),
                "licence_source": (up / "LICENSE.md").as_uri(),
            },
        }
    }


def run(mutate=lambda root, pins: None) -> tuple:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        pins = tree(root)
        mutate(root, pins)
        path = root / "pins.json"
        path.write_text(json.dumps(pins))
        result = subprocess.run(
            [sys.executable, str(CHECKER), str(path)], capture_output=True, text=True
        )
        return result.returncode, result.stdout + result.stderr


def entry(root: Path, pins: dict, name: str) -> dict:
    return pins["fonts"][str(root / "vendored" / name)]


def test_identical_files_pass():
    rc, out = run()
    check("identical fonts and licences pass", rc == 0, f"rc={rc}\n{out}")


def test_a_font_that_differs_from_upstream_fails():
    def mutate(root, pins):
        (root / "upstream" / "plain.woff2").write_bytes(b"changed upstream")

    rc, out = run(mutate)
    check("a font differing from upstream fails", rc == 1 and "Plain.woff2 differs" in out, out)


def test_a_licence_that_differs_from_upstream_fails():
    def mutate(root, pins):
        entry(root, pins, "Plain.woff2")["licence_source"] = (root / "upstream" / "LICENSE.md").as_uri()

    rc, out = run(mutate)
    check("a licence differing from upstream fails", rc == 1 and "OFL-Plain.txt differs" in out, out)


def test_the_member_is_the_one_compared():
    def mutate(root, pins):
        entry(root, pins, "Archived.woff2")["member"] = OTHER_MEMBER

    rc, out = run(mutate)
    check("another archive member fails", rc == 1 and "Archived.woff2 differs" in out, out)


def test_the_archive_hash_is_checked_before_extracting():
    def mutate(root, pins):
        entry(root, pins, "Archived.woff2")["archive_sha256"] = "0" * 64

    rc, out = run(mutate)
    check("a wrong archive hash fails", rc == 1 and "release.zip has SHA-256" in out, out)


def test_the_recorded_hash_is_checked():
    def mutate(root, pins):
        entry(root, pins, "Plain.woff2")["sha256"] = "0" * 64

    rc, out = run(mutate)
    check("a wrong recorded font hash fails", rc == 1 and "pinned " + "0" * 64 in out, out)


def test_an_unreachable_source_fails():
    def mutate(root, pins):
        entry(root, pins, "Plain.woff2")["source"] = (root / "upstream" / "missing.woff2").as_uri()

    rc, out = run(mutate)
    check("an unreachable source fails", rc == 1 and "Plain.woff2:" in out, out)


if __name__ == "__main__":
    test_identical_files_pass()
    test_a_font_that_differs_from_upstream_fails()
    test_a_licence_that_differs_from_upstream_fails()
    test_the_member_is_the_one_compared()
    test_the_archive_hash_is_checked_before_extracting()
    test_the_recorded_hash_is_checked()
    test_an_unreachable_source_fails()

    print()
    if failures:
        print(f"{len(failures)} failures: {', '.join(failures)}")
        sys.exit(1)
    print("all green")
