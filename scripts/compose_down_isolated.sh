#!/usr/bin/env bash
# Runs `docker compose down --volumes --rmi local` for a throwaway Compose
# project, refusing to do it for the main tree.
#
# The blast radius of this command is whatever project name it resolves to,
# and that name falls back to `eternia` whenever a `.env` is missing or a
# variable is unset. A caller that computed the name from a tree that has
# since lost its `.env` would therefore tear down the main tree's caches, so
# the name is asserted here rather than trusted by the caller.
set -euo pipefail

project="${1:-}"

# One clause, so there is no second one for a mutation to hide behind: the
# name must be `eternia-` followed by something. That admits every throwaway
# project `make worktree` creates and excludes the main tree's `eternia`, an
# empty name and any project belonging to someone else.
case "$project" in
  eternia-?*) ;;
  *)
    echo "refusing to run 'docker compose down --volumes' for project '${project:-<empty>}':" >&2
    echo "only a throwaway project named 'eternia-<something>' may be torn down" >&2
    exit 2
    ;;
esac

ETERNIA_PROJECT="$project" docker compose down --volumes --rmi local >/dev/null 2>&1 || true
