#!/bin/bash
# The part of install.sh and install.bat that runs in the container. This folder is /toolchain there.
set -euo pipefail
source /toolchain/versions.env
cd /rattle
[ -d .git ] || { git init -q .; git remote add origin "$RATTLE_REPO"; }
git cat-file -e "$RATTLE_COMMIT^{commit}" 2> /dev/null || git fetch -q --depth 1 origin "$RATTLE_COMMIT"
git checkout -q "$RATTLE_COMMIT"

new=$(mktemp -d)
curl -fsSL "$RATTLE_PREBUILT" | tar -xz -C "$new" rattle
echo "$RATTLE_SHA256  $new/rattle" | sha256sum --check
mkdir -p rattle/build
install -m 755 "$new/rattle" rattle/build/rattle
