#!/bin/bash
# Runs a command in the toolchain's container, in this repository. For example: toolchain/run.sh bazel build //...
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
exec docker run --rm --interactive --init --platform linux/amd64 \
  --cpuset-cpus "${CPUS:-0-5}" --memory "${MEMORY:-11g}" --memory-swap "${MEMORY_SWAP:-15g}" \
  -v rattle-toolchain:/rattle -v rattle-bazel-cache:/root/.cache -v "$root:/work" \
  discord-rt-toolchain "$@"
