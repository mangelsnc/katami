#!/usr/bin/env bash
# A project whose name merely begins with a kept name must be reported as
# stray. An unanchored keep-regex (`^(eternia|cryptografree)` without the
# closing `$`) silently keeps every `eternia*` project, which is how
# `make docker-stray` reported nothing while four orphan sets existed.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

probe="eternia-anchorprobe-$$"
volume="${probe}_target-cache"

cleanup() {
  docker volume rm "$volume" >/dev/null 2>&1 || true
}
trap cleanup EXIT

docker volume create "$volume" >/dev/null

out=$(bash scripts/docker_stray.sh)

if ! echo "$out" | grep -q -- "$probe"; then
  echo "FAIL: '$probe' begins with the kept name 'eternia' and was not reported as stray"
  echo "$out"
  exit 1
fi

# The prefix must be what makes it stray, not the suffix: the kept name itself
# stays out of the list, or the check would pass with everything reported.
if echo "$out" | grep -qE '(^|[^-])\beternia_\{'; then
  echo "FAIL: the main tree's own project was reported as stray"
  echo "$out"
  exit 1
fi

echo "a project beginning with a kept name is reported as stray OK"
