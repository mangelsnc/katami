#!/usr/bin/env python3
"""Fails unless every vendored font and licence is what its upstream serves.

Each entry under `fonts` in the pins file (default docs/design/pins.json) is
re-downloaded from its recorded `source` and `licence_source` and compared
byte for byte with the vendored file (ADR 0026 section 5). An entry with a
`member` names a release archive: the archive must match `archive_sha256`
before the member is extracted from it.

Needs the network, so it is not part of `make check`.
"""
import hashlib
import io
import json
import sys
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_PINS = ROOT / "docs" / "design" / "pins.json"


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


class Upstream:
    def __init__(self):
        self._cache = {}

    def fetch(self, url: str) -> bytes:
        if url not in self._cache:
            with urllib.request.urlopen(url, timeout=60) as response:
                self._cache[url] = response.read()
        return self._cache[url]


def upstream_font(upstream: Upstream, pin: dict) -> bytes:
    data = upstream.fetch(pin["source"])
    if "member" not in pin:
        return data
    if sha256(data) != pin["archive_sha256"]:
        raise ValueError(
            f"archive {pin['source']} has SHA-256 {sha256(data)}, "
            f"pinned {pin['archive_sha256']}"
        )
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        return archive.read(pin["member"])


def check(pins_path: Path, upstream: Upstream) -> list:
    fonts = json.loads(pins_path.read_text())["fonts"]
    if not fonts:
        return [f"{pins_path} pins no font"]

    failures = []
    for font, pin in fonts.items():
        vendored = (ROOT / font).read_bytes()
        if sha256(vendored) != pin["sha256"]:
            failures.append(f"{font}: SHA-256 {sha256(vendored)}, pinned {pin['sha256']}")

        try:
            if upstream_font(upstream, pin) == vendored:
                print(f"{font} identical to upstream")
            else:
                origin = pin["source"] + (f" member {pin['member']}" if "member" in pin else "")
                failures.append(f"{font} differs from {origin}")
        except Exception as error:
            failures.append(f"{font}: {error}")

        licence = pin["licence"]
        try:
            if upstream.fetch(pin["licence_source"]) == (ROOT / licence).read_bytes():
                print(f"{licence} identical to upstream")
            else:
                failures.append(f"{licence} differs from {pin['licence_source']}")
        except Exception as error:
            failures.append(f"{licence}: {error}")
    return failures


def main() -> int:
    pins_path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_PINS
    failures = check(pins_path, Upstream())
    for failure in failures:
        print(failure, file=sys.stderr)
    if failures:
        return 1
    print("every vendored font and licence matches its upstream OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
