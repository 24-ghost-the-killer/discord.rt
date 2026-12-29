#!/bin/bash
# Lets AFL++ look for input that breaks a parser. It learns from the ways that the finished program takes. Everything stays in a container
# without a network. Each input that it finds is in build/encryption/afl/out/PART/default/crashes or hangs, and `afl PART FILE` or `input PART FILE` runs it again.
#
#   toolchain/encryption/afl.sh 3600             each part for an hour, WORKERS at a time
#   toolchain/encryption/afl.sh 600 tree frame   only these, for ten minutes
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
seconds=${1:-3600}
shift || true
[ $# -gt 0 ] || set -- certificate signature handshake records message tree frame session packet ogg json response request frames opus mp3
# Git ignores this folder.
work=$root/build/encryption/afl
mkdir -p "$work"
docker build --quiet -t discord-rt-qemu "$root/toolchain/encryption/qemu"
"$root/toolchain/run.sh" bazel build //tests/afl:afl //tests/afl:input
for program in afl input; do
  "$root/toolchain/run.sh" cat "bazel-bin/tests/afl/$program" > "$work/$program"
  chmod +x "$work/$program"
done
"$root/toolchain/run.sh" bash -c 'rm -rf /tmp/seeds && for it in afl input; do bazel-bin/tests/afl/$it seeds /tmp/seeds || exit 1; done && tar -cC /tmp seeds' | tar -xC "$work"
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
