#!/usr/bin/env bash
# `make worktree-clean` must remove the cache volumes of the worktree it
# removes, under the project name that worktree resolved to. Reading the name
# after the directory is gone is impossible, so this fails if the target ever
# stops reading it first.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="cleancheck-$$"
tree="$root/../eternia-$name"
project="eternia-$name"

cleanup() {
  for suffix in cargo-registry npm-cache target-cache; do
    docker volume rm "${project}_${suffix}" >/dev/null 2>&1 || true
  done
  docker network rm "${project}_default" >/dev/null 2>&1 || true
  git worktree remove --force "$tree" >/dev/null 2>&1 || true
  git branch -D "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

git worktree add -q "$tree" -b "$name" >/dev/null
echo "ETERNIA_PROJECT=$project" > "$tree/.env"
# The volumes are materialised through the worktree's own Compose project, so
# they are owned by it exactly as `make worktree` leaves them.
# `--all-resources` creates every declared volume while naming only `dev`,
# whose image is absent, so no container is created to hold one: a container
# surviving in `created` state would make worktree-clean fail below for a
# reason that is not worktree-clean's.
(cd "$tree" && ETERNIA_PROJECT="$project" docker compose --all-resources up --no-start --no-build dev >/dev/null 2>&1) || true

created=$(docker volume ls --format '{{.Name}}' | grep -cE "^${project}_" || true)
if [ "$created" -ne 3 ]; then
  echo "FAIL: Compose materialised $created of the 3 cache volumes for $project; worktree-clean would have nothing to remove"
  exit 1
fi

make --no-print-directory worktree-clean "N=$name" >/dev/null

if [ -d "$tree" ]; then
  echo "FAIL: the worktree at $tree was not removed"
  exit 1
fi

remaining=$(docker volume ls --format '{{.Name}}' | grep -E "^${project}_" || true)
if [ -n "$remaining" ]; then
  echo "FAIL: worktree-clean left these volumes behind:"
  echo "$remaining"
  exit 1
fi

echo "worktree-clean removed the worktree and its cache volumes OK"
