#!/bin/bash
# Builds the pinned Rattle compiler from its source, and installs it only if it has the hash in versions.env. So it does
# the same as ./install.sh, but trusts nobody's copy.
#
# Rattle says that this takes 4 to 6 hours on 12 cores with 32 GB of memory. With less, set how much runs at once, as in:
#
#   JOBS=4 JOB_MEMORY=2 MEMORY=12g toolchain/bootstrap.sh
#
# A run can be silent for an hour. It works in a volume of its own, rattle-bootstrap, so that a compiler that is
# installed already stays until the new one is ready. `docker volume rm rattle-bootstrap` frees its space.
#
# This project has only tried how it starts, and what it does with a finished compiler. Nobody has run it to the end here.
set -euo pipefail
cd "$(dirname "$0")"
source versions.env

docker build --quiet --platform linux/amd64 -t discord-rt-toolchain . > /dev/null
docker volume create rattle-bootstrap > /dev/null
docker volume create rattle-toolchain > /dev/null
docker run --rm --init --platform linux/amd64 \
  ${CPUS:+--cpuset-cpus "$CPUS"} ${MEMORY:+--memory "$MEMORY"} \
  ${JOBS:+-e JOBS="$JOBS"} ${JOB_MEMORY:+-e JOB_MEMORY="$JOB_MEMORY"} \
  -e RATTLE_REPO="$RATTLE_REPO" -e RATTLE_COMMIT="$RATTLE_COMMIT" -e RATTLE_SHA256="$RATTLE_SHA256" \
  -v rattle-bootstrap:/bootstrap -v rattle-toolchain:/rattle discord-rt-toolchain bash -euo pipefail -c '
    fetch() {
      cd "$1"
      [ -d .git ] || { git init -q .; git remote add origin "$RATTLE_REPO"; }
      git cat-file -e "$RATTLE_COMMIT^{commit}" 2> /dev/null || git fetch -q --depth 1 origin "$RATTLE_COMMIT"
      git checkout -q "$RATTLE_COMMIT"
    }
    fetch /bootstrap
    cd /bootstrap/rattle
    ./bootstrap.sh

    # A different hash means another compiler than the one that this project is tested with, so it is not installed.
    echo "$RATTLE_SHA256  /bootstrap/rattle/build/rattle" | sha256sum --check
    fetch /rattle
    mkdir -p rattle/build
    install -m 755 /bootstrap/rattle/build/rattle rattle/build/rattle'
echo "The compiler is ready. Try: toolchain/run.sh bazel build //..."
