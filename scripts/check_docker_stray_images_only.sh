#!/usr/bin/env bash
# docker_stray.sh exits 0 whenever it lists, whichever of images and volumes
# it found. The checks that call it run under `set -e`, so a listing that ends
# in a non-zero status kills them before they can say why.
#
# A stand-in `docker` first on PATH answers the listings: no real image or
# volume is created.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

stub=$(mktemp -d)
trap 'rm -rf "$stub"' EXIT

cat > "$stub/docker" <<'EOF'
#!/usr/bin/env bash
case "$1 $2 $3" in
  "images --format {{.Repository}}") printf '%s' "${STUB_IMAGES:-}" ;;
  "volume ls "*) printf '%s' "${STUB_VOLUMES:-}" ;;
  images*) echo "1.2GB" ;;
esac
EOF
chmod +x "$stub/docker"

image="eternia-stubprobe-$$"
volume="eternia-stubvol-$$"

run() {
  local label=$1 images=$2 volumes=$3 status=0 out
  out=$(STUB_IMAGES=$images STUB_VOLUMES=$volumes PATH="$stub:$PATH" \
    bash scripts/docker_stray.sh 2>&1) || status=$?
  if [ "$status" -ne 0 ]; then
    echo "FAIL: docker_stray.sh exited $status for $label"
    echo "$out"
    exit 1
  fi
  if [ -n "$images" ]; then
    if ! grep -qE -- "^  ${image}-dev +" <<<"$out" || ! grep -q -- "docker rmi ${image}-dev" <<<"$out"; then
      echo "FAIL: $label: the stray image or its removal command is missing"
      echo "$out"
      exit 1
    fi
  fi
  if [ -n "$volumes" ]; then
    if ! grep -q -- "${volume}_{" <<<"$out" || ! grep -q -- "docker volume rm .*${volume}" <<<"$out"; then
      echo "FAIL: $label: the stray volume or its removal command is missing"
      echo "$out"
      exit 1
    fi
  fi
}

run "images only" "${image}-dev"$'\n' ""
run "volumes only" "" "${volume}_target-cache"$'\n'
run "both" "${image}-dev"$'\n' "${volume}_target-cache"$'\n'

echo "docker-stray exits 0 for images only, volumes only and both OK"
