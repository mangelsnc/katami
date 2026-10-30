#!/usr/bin/env bash
# Proves that a worktree's /work/target is not the main tree's, by round trip.
#
# Reading `docker compose config` would only prove the names differ; this
# writes a marker through one tree's container and fails if the other's
# container can read it, which is the property that makes a mutation probe in
# a scratch worktree mean anything.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="isocheck-$$"
tree="$root/../eternia-$name"
marker="isolation-$$.marker"

cleanup() {
  ETERNIA_PROJECT="eternia-$name" docker compose down --volumes --rmi local >/dev/null 2>&1 || true
  git worktree remove --force "$tree" >/dev/null 2>&1 || true
  git branch -D "$name" >/dev/null 2>&1 || true
  docker compose run --rm -T dev sh -c "rm -f /work/target/$marker" >/dev/null 2>&1 || true
}
trap cleanup EXIT

git worktree add -q "$tree" -b "$name" >/dev/null
echo "ETERNIA_PROJECT=eternia-$name" > "$tree/.env"
# A worktree checks out HEAD, so without this the probe would judge the
# committed compose file rather than the one being changed.
cp docker-compose.yml "$tree/docker-compose.yml"

docker compose run --rm -T dev sh -c "mkdir -p /work/target && echo main > /work/target/$marker"

if (cd "$tree" && docker compose run --rm -T dev sh -c "test -f /work/target/$marker"); then
  echo "FAIL: the worktree's container reads a marker written from the main tree's /work/target"
  exit 1
fi

(cd "$tree" && docker compose run --rm -T dev sh -c "mkdir -p /work/target && echo worktree > /work/target/$marker")

found=$(docker compose run --rm -T dev sh -c "cat /work/target/$marker")
if [ "$found" != "main" ]; then
  echo "FAIL: the main tree's /work/target holds '$found', written from the worktree"
  exit 1
fi

echo "worktree and main tree have separate /work/target OK"
