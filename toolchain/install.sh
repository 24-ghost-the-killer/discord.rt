#!/bin/bash
# Installs the pinned Rattle compiler and sources in a Docker volume, in minutes.
#
# The compiler is an unofficial copy, since Anthropic publishes none. It is only installed if its hash is the one in
# versions.env. To trust nobody's copy, run ./bootstrap.sh in place of this, which takes hours and gives the same file.
set -euo pipefail
cd "$(dirname "$0")"
source versions.env

docker build --quiet --platform linux/amd64 -t discord-rt-toolchain . > /dev/null
docker volume create rattle-toolchain > /dev/null
docker run --rm --init --platform linux/amd64 \
  -e RATTLE_REPO="$RATTLE_REPO" -e RATTLE_COMMIT="$RATTLE_COMMIT" \
  -e RATTLE_SHA256="$RATTLE_SHA256" -e RATTLE_PREBUILT="$RATTLE_PREBUILT" \
  -v rattle-toolchain:/rattle discord-rt-toolchain bash -euo pipefail -c '
    cd /rattle
    [ -d .git ] || { git init -q .; git remote add origin "$RATTLE_REPO"; }
    git cat-file -e "$RATTLE_COMMIT^{commit}" 2> /dev/null || git fetch -q --depth 1 origin "$RATTLE_COMMIT"
    git checkout -q "$RATTLE_COMMIT"

    new=$(mktemp -d)
    curl -fsSL "$RATTLE_PREBUILT" | tar -xz -C "$new" rattle
    echo "$RATTLE_SHA256  $new/rattle" | sha256sum --check
    mkdir -p rattle/build
    install -m 755 "$new/rattle" rattle/build/rattle'
echo "The compiler is ready. Try: toolchain/run.sh bazel build //..."
