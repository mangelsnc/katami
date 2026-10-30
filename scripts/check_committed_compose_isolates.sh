#!/usr/bin/env bash
# Both the working-tree and the committed docker-compose.yml must resolve a
# worktree to its own Compose project.
#
# The other isolation checks copy the working-tree file into their probe
# worktree, so that a fix can be validated before it is committed. That alone
# leaves them blind to what is committed: with `name: eternia` in HEAD and a
# correct working-tree file, every one of them passes while a real worktree
# created from that commit shares the main tree's cache. This check reads both.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

probe_project="eternia-committedprobe"

resolves_isolated() {
  local file="$1" label="$2" dir name
  dir=$(mktemp -d)
  cp "$file" "$dir/docker-compose.yml"
  echo "ETERNIA_PROJECT=$probe_project" > "$dir/.env"
  name=$( (cd "$dir" && docker compose config --format json) \
    | python3 -c 'import json,sys; print(json.load(sys.stdin)["name"])' )
  rm -rf "$dir"

  if [ "$name" != "$probe_project" ]; then
    echo "FAIL: the $label docker-compose.yml resolves a worktree to '$name', not its own project"
    echo "a tree built from it would share the main tree's /work/target"
    return 1
  fi
  echo "  $label docker-compose.yml resolves to '$name'"
}

committed=$(mktemp)
trap 'rm -f "$committed"' EXIT
git show HEAD:docker-compose.yml > "$committed"

resolves_isolated docker-compose.yml "working-tree" || exit 1
resolves_isolated "$committed" "committed" || exit 1

echo "both the working-tree and committed compose files isolate a worktree OK"
