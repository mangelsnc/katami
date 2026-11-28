#!/usr/bin/env bash
# When `git worktree remove` refuses on genuinely uncommitted work, nothing
# destructive may follow it.
#
# The failure this pins takes the main tree's caches with it. Deleting the
# generated `.env` before the removal leaves a refused tree resolving back to
# `eternia`, and a `docker compose down --volumes` that runs regardless of the
# refusal then tears down the main tree's volumes under that name.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="refusecheck-$$"
tree="$root/../eternia-$name"
project="eternia-$name"

cleanup() {
  rm -rf "$tree"
  git worktree prune >/dev/null 2>&1 || true
  git branch -D "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

git worktree add -q "$tree" -b "$name" >/dev/null
echo "ETERNIA_PROJECT=$project" > "$tree/.env"
echo "work in progress" > "$tree/UNCOMMITTED-$$.txt"

# The main tree's caches must outlive the refusal, so they have to exist
# before it. These are the real volumes: the check creates them only if a
# previous build has not, and labelled as Compose would, because Compose skips
# an unlabelled volume and a teardown wrongly aimed at `eternia` would then
# pass unnoticed.
bash scripts/compose_volume.sh eternia cargo-registry npm-cache target-cache

status=0
make --no-print-directory worktree-clean "N=$name" >/dev/null 2>&1 || status=$?

if [ "$status" -eq 0 ]; then
  echo "FAIL: worktree-clean exited 0 although the removal was refused"
  exit 1
fi

if [ ! -d "$tree" ]; then
  echo "FAIL: the worktree was removed despite holding uncommitted work"
  exit 1
fi

if [ ! -f "$tree/.env" ]; then
  echo "FAIL: the surviving worktree lost its .env, so it now resolves to '$(bash scripts/compose_project.sh "$tree")' and shares the main tree's cache"
  exit 1
fi

resolved=$(bash scripts/compose_project.sh "$tree")
if [ "$resolved" != "$project" ]; then
  echo "FAIL: the surviving worktree resolves to '$resolved', expected '$project'"
  exit 1
fi

for suffix in cargo-registry npm-cache target-cache; do
  if [ -z "$(docker volume ls -q --filter "name=^eternia_${suffix}$")" ]; then
    echo "FAIL: worktree-clean destroyed the main tree's eternia_${suffix} on a refused removal"
    exit 1
  fi
done

echo "a refused worktree-clean leaves the tree, its .env and the main tree's caches intact OK"
