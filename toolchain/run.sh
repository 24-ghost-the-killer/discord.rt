#!/bin/bash
# Runs a command in the toolchain's container, in this repository. For example:
#
#   toolchain/run.sh bazel test //...     runs the tests, in under a minute once the standard library is built
#   toolchain/run.sh bazel build //...    checks the proofs too
#
# The container stays, so that Bazel does. `docker rm -f discord-rt` stops it, and loses nothing.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
if [ -z "$(docker ps --quiet --filter name='^discord-rt$')" ]; then
  docker run --detach --rm --init --name discord-rt --platform linux/amd64 \
    --cpuset-cpus "${CPUS:-0-7}" --memory "${MEMORY:-11g}" --memory-swap "${MEMORY_SWAP:-15g}" \
    -v rattle-toolchain:/rattle -v rattle-bazel-cache:/root/.cache -v "$root:/work" \
    discord-rt-toolchain sleep infinity > /dev/null
fi
exec docker exec --interactive discord-rt "$@"
