#!/usr/bin/env bash
# A worktree that no longer exists leaves cache volumes behind, and those must
# be findable. Isolating caches per worktree without this would rebuild the
# sprawl the single shared project name was introduced to stop.
#
# The script only lists: the volumes created here are removed by this check,
# and the ones it reports are left for the owner to judge.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="deadcheck-$$"
tree="$root/../eternia-$name"
project="eternia-$name"

cleanup() {
  for suffix in cargo-registry npm-cache target-cache; do
    docker volume rm "${project}_${suffix}" >/dev/null 2>&1 || true
  done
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
for suffix in cargo-registry npm-cache target-cache; do
  docker volume create "${project}_${suffix}" >/dev/null
done

list_stray
if echo "$out" | grep -q -- "$project"; then
  echo "FAIL: '$project' was listed as stray while its worktree is still checked out"
  echo "$out"
  exit 1
fi

git worktree remove --force "$tree"
git branch -D "$name" >/dev/null

list_stray
if ! echo "$out" | grep -q -- "$project"; then
  echo "FAIL: '$project' has no live worktree and was not listed as stray"
  echo "$out"
  exit 1
fi

# Listing is not removing: a name match is not proof of ownership.
if [ -z "$(docker volume ls -q --filter "name=^${project}_target-cache$")" ]; then
  echo "FAIL: docker_stray.sh removed a volume instead of only listing it"
  exit 1
fi

echo "a dead worktree's cache volumes are listed, and not removed OK"
