#!/bin/bash
# Puts library/dave and davey, the library behind discord.js, into the same calls. Everything stays on this computer.
#
#   toolchain/encryption/davey.sh                 1,040 changes, and 180 with lost, repeated and late messages
#   toolchain/encryption/davey.sh SEED CHANGES 0  one call, and 1 instead of 0 for the lost messages. TRACE=1 shows each step
#
# The image and all packages have a fixed hash. `npm ci` is the only step with a network.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
image=node:22-trixie-slim@sha256:45721e27b64d8e502e2f73c1662ecc4ec1e21da6c750402cbff7b508b4e42298
# Git ignores this folder.
work=$root/build/encryption/davey
mkdir -p "$work"
cp "$root"/toolchain/encryption/davey/* "$work"
"$root/toolchain/run.sh" bazel build //tests/davey:davey
"$root/toolchain/run.sh" cat bazel-bin/tests/davey/davey > "$work/call"
chmod +x "$work/call"
docker run --rm --platform linux/amd64 -v "$work:/w" -w /w "$image" npm ci --ignore-scripts --no-audit --no-fund

one() {
  docker run --rm --network none --platform linux/amd64 --cpus 1.5 -e TRACE="${TRACE:-}" -v "$work:/w" -w /w "$image" \
    node davey.mjs ./call "$1" "$2" "$3" 2>&1 | tail -n "${LINES_SHOWN:-20}"
}
export -f one
export work image
if [ $# -gt 0 ]; then
  LINES_SHOWN=100000 one "$@"
else
  printf '%s\n' '11 260 0' '12 260 0' '13 260 0' '14 260 0' '21 60 1' '23 60 1' '25 60 1' |
    xargs -P 2 -I{} bash -c 'set -o pipefail; one {}'
fi
