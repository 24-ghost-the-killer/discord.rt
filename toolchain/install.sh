#!/bin/bash
# Installs the pinned Rattle compiler and sources in a Docker volume, in minutes. On Windows, install.bat does it.
#
# The compiler is an unofficial copy, since Anthropic publishes none. It is only installed if its hash is the one in
# versions.env. To trust nobody's copy, run ./bootstrap.sh in place of this, which takes hours and gives the same file.
set -euo pipefail
cd "$(dirname "$0")"
case $(uname -s) in MINGW* | MSYS*) echo "On Windows, run toolchain\\install.bat in place of this."; exit 1 ;; esac

docker build --quiet --platform linux/amd64 -t discord-rt-toolchain . > /dev/null
docker volume create rattle-toolchain > /dev/null
docker run --rm --init --platform linux/amd64 -v rattle-toolchain:/rattle -v "$PWD:/toolchain:ro" \
  discord-rt-toolchain bash /toolchain/install_inside.sh
echo "The compiler is ready. Try: toolchain/run.sh bazel build //..."
