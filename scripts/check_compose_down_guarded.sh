#!/usr/bin/env bash
# Every `docker compose down --volumes` goes through compose_down_isolated.sh,
# which refuses to run for the main tree's project.
#
# The blast radius of that command is whatever project name it resolves to,
# and the name falls back to `eternia` whenever a `.env` is missing or a
# variable is unset. A cleanup path that can wipe the main tree is worse than
# one that leaves a stray volume, so the guard is structural rather than a
# habit: this fails if any caller writes the raw command again.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

guard="scripts/compose_down_isolated.sh"

test -f "$guard" || { echo "FAIL: $guard is missing"; exit 1; }

self="scripts/check_compose_down_guarded.sh"

unguarded=$(grep -rnE -- '(docker[[:space:]]+)?compose[[:space:]]+down' Makefile scripts/ \
  | grep -v "^${guard}:" \
  | grep -v "^${self}:" \
  | grep -vE '^[^:]+:[0-9]+:[[:space:]]*#' || true)

if [ -n "$unguarded" ]; then
  echo "FAIL: these call 'docker compose down' directly instead of through $guard:"
  echo "$unguarded"
  exit 1
fi

# The guard is only worth requiring if it actually refuses. A guard that
# passed everything through would satisfy the grep above and protect nothing.
#
# These names are pushed through a stubbed `docker` on PATH rather than the
# real one. A guard that has stopped refusing must be *caught*, not obeyed:
# invoking it for real with `eternia` would tear down the main tree's volumes
# at exactly the moment the guard is broken.
stub=$(mktemp -d)
trap 'rm -rf "$stub"' EXIT
cat > "$stub/docker" <<'STUB'
#!/usr/bin/env bash
echo "docker $*" >> "$STUB_LOG"
STUB
chmod +x "$stub/docker"

for project in eternia "" cryptografree eternia_target-cache ETERNIA; do
  : > "$stub/log"
  if STUB_LOG="$stub/log" PATH="$stub:$PATH" bash "$guard" "$project" >/dev/null 2>&1; then
    echo "FAIL: $guard accepted project '${project:-<empty>}', which is not a throwaway project"
    exit 1
  fi
  if [ -s "$stub/log" ]; then
    echo "FAIL: $guard reached docker for project '${project:-<empty>}':"
    cat "$stub/log"
    exit 1
  fi
done

# ...and a guard that refused everything would pass the loop above while
# leaving every throwaway project's volumes behind. A real teardown is run
# here against a project that exists only for this check.
probe="eternia-guardprobe-$$"
docker volume create "${probe}_target-cache" >/dev/null
if ! bash "$guard" "$probe" >/dev/null 2>&1; then
  docker volume rm "${probe}_target-cache" >/dev/null 2>&1 || true
  echo "FAIL: $guard refused '$probe', a throwaway project it must accept"
  exit 1
fi
if [ -n "$(docker volume ls -q --filter "name=^${probe}_target-cache$")" ]; then
  docker volume rm "${probe}_target-cache" >/dev/null 2>&1 || true
  echo "FAIL: $guard accepted '$probe' but did not remove its volumes"
  exit 1
fi

echo "every 'docker compose down' is guarded; the guard refuses the main tree and tears down a throwaway OK"
