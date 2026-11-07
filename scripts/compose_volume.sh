#!/usr/bin/env bash
# Creates each volume <project>_<name> carrying the labels Compose puts on a
# project volume, unless it already exists.
#
# `docker compose down --volumes` skips a volume whose labels do not name its
# project (Compose 5.7.0 prints "Volume was not created by Docker Compose"), so
# a fixture made with a bare `docker volume create` is one no real teardown
# ever removes, and a check built on it stops depending on the teardown.
set -euo pipefail

project="${1:-}"
test -n "$project" && test "$#" -ge 2 || {
  echo "usage: compose_volume.sh <project> <name>..." >&2
  exit 2
}
shift

for name in "$@"; do
  volume="${project}_${name}"
  if [ -z "$(docker volume ls -q --filter "name=^${volume}$")" ]; then
    docker volume create \
      --label "com.docker.compose.project=${project}" \
      --label "com.docker.compose.volume=${name}" \
      "$volume" >/dev/null
  fi
done
