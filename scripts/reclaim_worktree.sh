#!/usr/bin/env bash
# Gives every file under a tree back to whoever runs this, and deletes nothing.
#
# Containers write web/node_modules and web/dist as root, and `git worktree
# remove` then fails part-way through: it has already deleted the tree's .git
# file and .env when it reaches a file it cannot delete. The chown runs in the
# web service's image, pinned in docker-compose.yml, so no new image is pulled.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
tree="${1:-}"

test -n "$tree" && test -d "$tree" || {
  echo "usage: reclaim_worktree.sh <tree>  (an existing directory)" >&2
  exit 2
}
tree=$(cd "$tree" && pwd)

uid=$(id -u)
gid=$(id -g)

if [ -z "$(find "$tree" \( ! -user "$uid" -o ! -group "$gid" \) -print -quit)" ]; then
  exit 0
fi

image=$(sed -n '/^  web:/,/^  [^ ]/s/^[[:space:]]*image:[[:space:]]*//p' "$root/docker-compose.yml" | head -1)
test -n "$image" || {
  echo "reclaim_worktree.sh: no image for the web service in docker-compose.yml" >&2
  exit 1
}

docker run --rm -v "$tree":/tree "$image" chown -R "$uid:$gid" /tree
