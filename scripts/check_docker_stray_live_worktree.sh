#!/usr/bin/env bash
# A live worktree's cache volumes are never listed as stray, and the keep-list
# is built from the Compose project name rather than the directory basename:
# the volume carries only the project name, so a keep-list of basenames keeps
# the wrong thing whenever the two differ.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="livecheck-$$"
tree="$root/../eternia-$name"
project="eternia-liveproject-$$"
volume="${project}_target-cache"

cleanup() {
  docker volume rm "$volume" >/dev/null 2>&1 || true
  git worktree remove --force "$tree" >/dev/null 2>&1 || true
  git branch -D "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

list_stray() {
  local status=0
  out=$(bash scripts/docker_stray.sh) || status=$?
  if [ "$status" -ne 0 ]; then
    echo "FAIL: docker_stray.sh failed with status $status"
    echo "$out"
    exit 1
  fi
}

git worktree add -q "$tree" -b "$name" >/dev/null
echo "ETERNIA_PROJECT=$project" > "$tree/.env"
docker volume create "$volume" >/dev/null

list_stray

if echo "$out" | grep -q -- "$project"; then
  echo "FAIL: '$project' is held by the live worktree at $tree and was listed as stray"
  echo "$out"
  exit 1
fi

# The directory basename differs from the project name here, so a keep-list
# built from basenames would have kept 'eternia-$name' and missed this volume.
if echo "$out" | grep -q -- "eternia-$name"; then
  echo "FAIL: the keep-list appears to be built from directory basenames"
  echo "$out"
  exit 1
fi

echo "a live worktree's cache is kept, matched by Compose project name OK"
