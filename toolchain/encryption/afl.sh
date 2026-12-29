#!/bin/bash
# Lets AFL++ look for input that breaks a parser. It learns from the ways that the finished program takes. Everything stays in a container
# without a network. Each input that it finds is in build/encryption/afl/out/PART/default/crashes or hangs, and `afl PART FILE` runs it again.
#
#   toolchain/encryption/afl.sh 3600             each part for an hour, four at a time
#   toolchain/encryption/afl.sh 600 tree frame   only these, for ten minutes
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
seconds=${1:-3600}
shift || true
[ $# -gt 0 ] || set -- certificate signature handshake records message tree frame session packet ogg
# Git ignores this folder.
work=$root/build/encryption/afl
mkdir -p "$work"
docker build --quiet -t discord-rt-qemu "$root/toolchain/encryption/qemu"
"$root/toolchain/run.sh" bazel build //tests/afl:afl
"$root/toolchain/run.sh" cat bazel-bin/tests/afl/afl > "$work/afl"
"$root/toolchain/run.sh" bash -c 'rm -rf /tmp/seeds && bazel-bin/tests/afl/afl seeds /tmp/seeds && tar -cC /tmp seeds' | tar -xC "$work"
chmod +x "$work/afl"
cp "$root/toolchain/encryption/qemu/fuzz.sh" "$work/"
run() {
  docker run --rm --init --network none --security-opt seccomp=unconfined -e WORKERS="${WORKERS:-4}" -v "$work:/w" discord-rt-qemu bash /w/fuzz.sh "$@"
}
# First the method itself: it has to find a mistake that is there on purpose.
if run 40 broken; then
  echo 'AFL++ finds nothing, not even what is broken on purpose.'
  exit 2
fi
rm -r "$work/out/broken"
run "$seconds" "$@"
