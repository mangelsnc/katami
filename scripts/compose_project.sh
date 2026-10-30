#!/usr/bin/env bash
# Prints the Compose project name a given tree resolves to.
#
# The name is what decides which cache volumes the tree mounts, so cleanup
# tooling has to compare these rather than directory basenames: a worktree
# directory and its project name are not required to match, and only the name
# appears on a volume.
set -euo pipefail

tree="${1:-.}"

if [ -f "$tree/.env" ]; then
  name=$(sed -n 's/^ETERNIA_PROJECT=//p' "$tree/.env" | tail -1)
  if [ -n "$name" ]; then
    echo "$name"
    exit 0
  fi
fi

echo eternia
