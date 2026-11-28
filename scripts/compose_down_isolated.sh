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

# The name must be `eternia-` followed by something, drawn only from the
# characters a Compose project name may carry. That admits every throwaway
# project `make worktree` creates and excludes the main tree's `eternia`, an
# empty name, any project belonging to someone else, and any name carrying a
# character that could act as a pattern further down.
case "$project" in
  eternia-*[!a-zA-Z0-9_.-]*)
    echo "refusing to run 'docker compose down --volumes' for project '${project}':" >&2
    echo "a project name may only contain letters, digits, '_', '.' and '-'" >&2
    exit 2
    ;;
  eternia-?*) ;;
  *)
    echo "refusing to run 'docker compose down --volumes' for project '${project:-<empty>}':" >&2
    echo "only a throwaway project named 'eternia-<something>' may be torn down" >&2
    exit 2
    ;;
esac

ETERNIA_PROJECT="$project" docker compose down --volumes --rmi local >/dev/null 2>&1 || true

# Compose only removes volumes it finds declared in the project's compose
# file, and `make worktree-clean` runs this after the worktree -- and its
# compose file -- is gone. Removing by name instead keeps teardown correct
# whatever Compose decides to look up.
#
# The prefix is matched as a literal string rather than as a pattern: a name
# interpolated into a regular expression could carry an alternation and reach
# volumes the clause above excludes. The character class in that clause and
# this literal match are each sufficient on their own, and
# scripts/check_compose_down_guarded.sh pushes a metacharacter name through
# both.
prefix="${project}_"
unremoved=""
while IFS= read -r volume; do
  case "$volume" in
    "$prefix"*) ;;
    *) continue ;;
  esac
  if ! docker volume rm "$volume" >/dev/null 2>&1; then
    # A volume that has already gone is not a failure; one still held by a
    # container is, and silence there is how a leak reads as a clean teardown.
    if docker volume inspect "$volume" >/dev/null 2>&1; then
      unremoved="${unremoved}${unremoved:+ }${volume}"
    fi
  fi
done <<EOF
$(docker volume ls --format '{{.Name}}')
EOF

if [ -n "$unremoved" ]; then
  echo "failed to remove these volumes of project '${project}': ${unremoved}" >&2
  exit 1
fi
