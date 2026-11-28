#!/usr/bin/env bash
# Lists the Docker images and cache volumes this project left behind, and
# prints the command that removes them. It never removes anything itself:
# the caller reads the list first, because a name match is not proof of
# ownership and another project may have picked the same prefix.
#
# A worktree that is still checked out is never listed. Neither is anything
# outside this project's naming (ADR 0003 keeps all work in containers, so
# these are rebuildable caches, not data).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
cd "$here/.."

# A volume carries the Compose project name, never the directory basename, so
# the keep-list is built from each live tree's resolved project name.
live=$(git worktree list --porcelain | awk '/^worktree /{print $2}')

keep='eternia|cryptografree'
for w in $live; do
  keep="${keep}|$(bash "$here/compose_project.sh" "$w")"
done
keep_re="^(${keep})\$"

stray_images=$(docker images --format '{{.Repository}}' 2>/dev/null \
  | grep -E -- '-dev$' \
  | sed 's/-dev$//' \
  | grep -vE "$keep_re" \
  | grep -E '^(eternia|t[0-9]|.*probe|.*mut|.*gaps|wt$)' \
  | sort -u || true)

stray_volumes=$(docker volume ls --format '{{.Name}}' 2>/dev/null \
  | grep -E '_(cargo-registry|npm-cache|target-cache)$' \
  | sed -E 's/_(cargo-registry|npm-cache|target-cache)$//' \
  | grep -vE "$keep_re" \
  | sort -u || true)

if [ -z "$stray_images" ] && [ -z "$stray_volumes" ]; then
  echo "no stray docker images or volumes"
  exit 0
fi

if [ -n "$stray_images" ]; then
  echo "Images with no live worktree:"
  for i in $stray_images; do
    size=$(docker images --format '{{.Size}}' "${i}-dev:latest" 2>/dev/null | head -1)
    printf '  %-32s %s\n' "${i}-dev" "${size:-?}"
  done
  echo
fi

if [ -n "$stray_volumes" ]; then
  echo "Cache volumes with no live worktree:"
  for v in $stray_volumes; do
    echo "  ${v}_{cargo-registry,npm-cache,target-cache}"
  done
  echo
fi

echo "These are build caches and rebuild on the next run. To remove them:"
echo
if [ -n "$stray_images" ]; then
  echo "  docker rmi $(for i in $stray_images; do printf '%s-dev ' "$i"; done)"
fi
if [ -n "$stray_volumes" ]; then
  echo "  docker volume rm \$(docker volume ls -q | grep -E '^($(echo "$stray_volumes" | paste -sd'|' -))_')"
fi
