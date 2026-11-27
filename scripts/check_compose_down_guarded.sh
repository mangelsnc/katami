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

failed=0

# The metacharacter names are the ones that matter most here. The refusal
# clause is a shell glob, which admits regex metacharacters happily, so a name
# carrying an alternation once reached volumes outside the asserted project.
for project in eternia "" cryptografree eternia_target-cache ETERNIA \
  'eternia-zz|^eternia_DECOY|^qq' 'eternia-.*' 'eternia-a$' 'eternia-[a-z]'; do
  : > "$stub/log"
  if STUB_LOG="$stub/log" PATH="$stub:$PATH" bash "$guard" "$project" >/dev/null 2>&1; then
    echo "FAIL: $guard accepted project '${project:-<empty>}', which is not a throwaway project"
    failed=1
  fi
  if [ -s "$stub/log" ]; then
    echo "FAIL: $guard reached docker for project '${project:-<empty>}':"
    cat "$stub/log"
    failed=1
  fi
done

# A volume named like one of the main tree's caches, standing where an
# injected alternation would reach it. It deliberately belongs to no Compose
# project: that is the state of the volumes the sweep must never touch.
decoy="eternia_downguard-decoy-$$"
trap 'docker volume rm "$decoy" >/dev/null 2>&1 || true; rm -rf "$stub"' EXIT
docker volume create "$decoy" >/dev/null 2>&1 || true

# ...and a guard that refused everything would pass the loop above while
# leaving every throwaway project's volumes behind. A real teardown is run
# here against a project that exists only for this check.
probe="eternia-guardprobe-$$"

probe_cleanup() {
  docker ps -aq --filter "label=com.docker.compose.project=${probe}" \
    | while IFS= read -r container; do docker rm -f "$container" >/dev/null 2>&1 || true; done
  for suffix in cargo-registry npm-cache target-cache; do
    docker volume rm "${probe}_${suffix}" >/dev/null 2>&1 || true
  done
  docker volume rm "eternia_downguard-decoy-$$" >/dev/null 2>&1 || true
  rm -rf "$stub"
}
trap probe_cleanup EXIT

# Compose materialises only the volumes of the services it is named, and the
# three caches are split across both services. Creating them by hand instead
# would leave them with no project behind them, which is not the state
# `make worktree` produces. Compose creates the declared volumes before any
# container, so all three appear even where the images are absent; the count
# below is what holds that.
ETERNIA_PROJECT="$probe" docker compose up --no-start --no-build web dev >/dev/null 2>&1 || true

created=$(docker volume ls --format '{{.Name}}' | grep -cE "^${probe}_" || true)
if [ "$created" -ne 3 ]; then
  echo "FAIL: Compose materialised $created of the 3 cache volumes for '$probe'; the teardown below would prove nothing"
  exit 1
fi

if ! bash "$guard" "$probe" >/dev/null 2>&1; then
  echo "FAIL: $guard refused '$probe', a throwaway project it must accept"
  failed=1
fi
remaining=$(docker volume ls --format '{{.Name}}' | grep -E "^${probe}_" || true)
if [ -n "$remaining" ]; then
  echo "FAIL: $guard accepted '$probe' but did not remove its volumes:"
  echo "$remaining"
  failed=1
fi

if ! docker volume ls --format '{{.Name}}' | grep -qxF "$decoy"; then
  echo "FAIL: tearing down '$probe' destroyed '$decoy', which belongs to no throwaway project"
  failed=1
fi

# Run for real, not through the stub: the question is whether a live sweep
# driven by an injected alternation reaches the decoy. A sweep reduced to a
# no-op would leave the decoy standing too, so this means something only
# alongside the removal asserted above.
bash "$guard" 'eternia-zz|^'"$decoy"'|^qq' >/dev/null 2>&1 || true
if ! docker volume ls --format '{{.Name}}' | grep -qxF "$decoy"; then
  echo "FAIL: $guard reached '$decoy' through a project name carrying an alternation"
  failed=1
fi

test "$failed" -eq 0 || exit 1

echo "every 'docker compose down' is guarded; the guard refuses the main tree and tears down a throwaway OK"
