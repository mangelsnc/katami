#!/bin/sh
# Builds the server binary twice from clean state and fails unless the two are
# byte-identical (ADR 0022, "Proof by rebuilding, not by assertion").
#
# Each build runs in its own image with no shared layer cache, so the second is
# not the first one handed back. The binary is extracted from the image rather
# than read from a mounted target directory: what rule 2 asks a third party to
# verify is the payload that ships.
set -eu

IMAGE_A=eternia-repro-a
IMAGE_B=eternia-repro-b
OUT=dist/repro

build_into() {
    image=$1
    destination=$2

    docker build --no-cache -f docker/Dockerfile.instance -t "$image" . >&2

    mkdir -p "$destination"
    container=$(docker create "$image")
    docker cp "$container:/usr/local/bin/eternia-server" "$destination/eternia-server" >&2
    docker rm -f "$container" >/dev/null
}

rm -rf "$OUT"
build_into "$IMAGE_A" "$OUT/a"
build_into "$IMAGE_B" "$OUT/b"

hash_of() {
    # The binary is piped in so the file name never enters the digest.
    sha256sum < "$1" | cut -d' ' -f1
}

a=$(hash_of "$OUT/a/eternia-server")
b=$(hash_of "$OUT/b/eternia-server")

echo ""
echo "  build a  $a  $OUT/a/eternia-server"
echo "  build b  $b  $OUT/b/eternia-server"
echo ""

if [ "$a" != "$b" ]; then
    echo "  the two builds differ: the build is not reproducible" >&2
    exit 1
fi

echo "  the two clean builds produced one binary: $a"
echo ""
