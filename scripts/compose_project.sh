#!/usr/bin/env bash
# Prints the Compose project name a given tree resolves to.
#
# The name is what decides which cache volumes the tree mounts, so cleanup
# tooling has to compare these rather than directory basenames: a worktree
# directory and its project name are not required to match, and only the name
# appears on a volume.
#
# Resolution follows Compose's own order for `${ETERNIA_PROJECT:-eternia}`:
# an exported variable wins over the tree's `.env`, and a value is stripped of
# surrounding whitespace and of one layer of matching quotes. A divergence
# here makes a keep-name that does not match the volume, which is how a live
# tree's cache gets printed in a removal command.
set -euo pipefail

tree="${1:-.}"

raw=""
if [ -n "${ETERNIA_PROJECT:-}" ]; then
  raw="$ETERNIA_PROJECT"
elif [ -f "$tree/.env" ]; then
  raw=$(sed -n 's/^[[:space:]]*ETERNIA_PROJECT[[:space:]]*=//p' "$tree/.env" | tail -1)
fi

raw="${raw#"${raw%%[![:space:]]*}"}"
raw="${raw%"${raw##*[![:space:]]}"}"

case "$raw" in
  \"*\") raw="${raw#\"}"; raw="${raw%\"}" ;;
  \'*\') raw="${raw#\'}"; raw="${raw%\'}" ;;
esac

if [ -n "$raw" ]; then
  echo "$raw"
else
  echo eternia
fi
