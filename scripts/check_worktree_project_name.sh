#!/usr/bin/env bash
# A worktree resolves to its own Compose project, and that project still
# begins with `katami-` so `make docker-stray` and a human can both find the
# volumes it leaves behind.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

name="namecheck-$$"
tree="$root/../katami-$name"

cleanup() {
  git worktree remove --force "$tree" >/dev/null 2>&1 || true
  git branch -D "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

git worktree add -q "$tree" -b "$name" >/dev/null
echo "KATAMI_PROJECT=katami-$name" > "$tree/.env"
cp docker-compose.yml "$tree/docker-compose.yml"

main=$(docker compose config --format json | python3 -c 'import json,sys; print(json.load(sys.stdin)["name"])')
wt=$(cd "$tree" && docker compose config --format json | python3 -c 'import json,sys; print(json.load(sys.stdin)["name"])')

if [ "$main" != "katami" ]; then
  echo "FAIL: the main tree's Compose project is '$main', expected exactly 'katami'"
  exit 1
fi

if [ "$wt" = "$main" ]; then
  echo "FAIL: the worktree resolves to '$wt', the same project as the main tree"
  exit 1
fi

case "$wt" in
  katami-?*) ;;
  *) echo "FAIL: the worktree's project '$wt' does not begin with 'katami-'"; exit 1;;
esac

echo "main tree is 'katami', worktree is '$wt' OK"
