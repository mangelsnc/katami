#!/usr/bin/env bash
# `make worktree-clean` must remove the worktree it is given and the cache
# volumes of that worktree, under the project name it resolved to. Reading the
# name after the directory is gone is impossible, so this fails if the target
# ever stops reading it first.
#
# The tree is shaped like one `make worktree` leaves: its volumes are ones
# Compose recognises as the project's, and it holds a file written from a
# container. On a Linux host that file is root-owned and stops `git worktree
# remove` part-way through unless worktree-clean hands the tree back first; on
# Docker Desktop it is owned by the user. Both are real shapes of
# `make worktree`, so the check accepts either and says which one it ran.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="cleancheck-$$"
tree="$root/../eternia-$name"
project="eternia-$name"

cleanup() {
  bash scripts/compose_down_isolated.sh "$project" || true
  for suffix in cargo-registry npm-cache target-cache; do
    docker volume rm "${project}_${suffix}" >/dev/null 2>&1 || true
  done
  docker network rm "${project}_default" >/dev/null 2>&1 || true
  if [ -d "$tree" ]; then
    bash scripts/reclaim_worktree.sh "$tree" >/dev/null 2>&1 || true
    rm -rf "$tree"
  fi
  git worktree prune >/dev/null 2>&1 || true
  git branch -D "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

git worktree add -q "$tree" -b "$name" >/dev/null
echo "ETERNIA_PROJECT=$project" > "$tree/.env"
# The volumes are materialised through the worktree's own Compose project, so
# they are owned by it exactly as `make worktree` leaves them.
# `--all-resources` creates every declared volume while naming only `dev`,
# whose image is absent, so the run creates no container of its own.
(cd "$tree" && ETERNIA_PROJECT="$project" docker compose --all-resources up --no-start --no-build dev >/dev/null 2>&1) || true

created=$(docker volume ls --format '{{.Name}}' | grep -cE "^${project}_" || true)
if [ "$created" -ne 3 ]; then
  echo "FAIL: Compose materialised $created of the 3 cache volumes for $project; worktree-clean would have nothing to remove"
  exit 1
fi

# A container must still write into the tree: what worktree-clean has to cope
# with is a file it may not own. `run --rm` leaves nothing behind to hold a
# volume once it exits.
(cd "$tree" && docker compose run --rm -T web \
  sh -c 'mkdir -p /work/web/node_modules/cleancheck && echo x > /work/web/node_modules/cleancheck/f') >/dev/null 2>&1 || true

written="$tree/web/node_modules/cleancheck/f"
if [ ! -f "$written" ]; then
  echo "FAIL: the container did not write $written, so this tree does not model one 'make worktree' leaves"
  exit 1
fi
if [ -n "$(find "$written" ! -user "$(id -u)" -print -quit)" ]; then
  echo "the container wrote as another user, so worktree-clean must hand the tree back"
else
  echo "the container wrote as the invoking user"
fi

status=0
out=$(make --no-print-directory worktree-clean "N=$name" 2>&1) || status=$?

if [ "$status" -ne 0 ]; then
  echo "FAIL: worktree-clean exited $status on a clean worktree holding a container-written file:"
  echo "$out"
  exit 1
fi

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

echo "worktree-clean removed a container-written worktree and its cache volumes OK"
