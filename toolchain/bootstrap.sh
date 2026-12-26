#!/bin/bash
# Builds the pinned Rattle compiler from source, in Docker. This takes hours, and runs detached.
# Follow it with: docker logs -f rattle-bootstrap
set -euo pipefail
cd "$(dirname "$0")"
source versions.env

docker build --platform linux/amd64 -t discord-rt-toolchain .
docker volume create rattle-toolchain > /dev/null

# Rattle picks its job count from the whole machine's CPUs and memory, so both are limited here.
docker run --detach --name rattle-bootstrap --init --platform linux/amd64 \
  --cpuset-cpus "${CPUS:-0-5}" --memory "${MEMORY:-11g}" --memory-swap "${MEMORY_SWAP:-15g}" \
  -e JOBS="${JOBS:-4}" -e JOB_MEMORY="${JOB_MEMORY:-2}" \
  -e RATTLE_REPO="$RATTLE_REPO" -e RATTLE_COMMIT="$RATTLE_COMMIT" \
  -v rattle-toolchain:/rattle discord-rt-toolchain bash -euo pipefail -c '
    cd /rattle
    [ -d .git ] || { git init -q .; git remote add origin "$RATTLE_REPO"; }
    git cat-file -e "$RATTLE_COMMIT^{commit}" 2> /dev/null || git fetch -q --depth 1 origin "$RATTLE_COMMIT"
    git checkout -q "$RATTLE_COMMIT"
    cd rattle && time ./bootstrap.sh'
