#!/usr/bin/env python3
"""Fails if the owner's runtime image is not pinned by digest (ADR 0022).

A floating tag can be repointed to different content without the repository
changing, which would make the reproducible build of rule 2 unprovable. Only
`FROM name@sha256:<64 hex>` is accepted.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCKERFILE = ROOT / "docker" / "Dockerfile.instance"
COMPOSE = ROOT / "deploy" / "compose.yml"

FROM_LINE = re.compile(r"(?mi)^FROM\s+(\S+)")
DIGEST_PINNED = re.compile(r"^[^\s@:]+(?::[^\s@/]+)?@sha256:[0-9a-f]{64}$")


def main() -> int:
    failures = []

    if not DOCKERFILE.is_file():
        failures.append(f"{DOCKERFILE.relative_to(ROOT)} is missing")
    else:
        froms = FROM_LINE.findall(DOCKERFILE.read_text())
        if not froms:
            failures.append(f"{DOCKERFILE.relative_to(ROOT)} has no FROM line")
        for image in froms:
            if not DIGEST_PINNED.match(image):
                failures.append(
                    f"{DOCKERFILE.relative_to(ROOT)}: base '{image}' is not "
                    "pinned by digest; use name@sha256:<64 hex> (ADR 0022)"
                )

    if not COMPOSE.is_file():
        failures.append(f"{COMPOSE.relative_to(ROOT)} is missing")

    for failure in failures:
        print(failure, file=sys.stderr)
    if failures:
        return 1
    print("the owner's runtime base is pinned by digest OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
