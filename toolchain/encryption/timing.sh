#!/bin/bash
# Does the finished program show a secret in which instructions it runs, or which addresses it uses? This runs each part of library/crypto that has a
# secret with 20 pairs of them, and compares every instruction and every address. The same addresses are a good sign, and no proof:
# nobody promises that a processor takes as long for each multiplication, and another version of the compiler may write other code.
#
#   toolchain/encryption/timing.sh        20 pairs
#   toolchain/encryption/timing.sh 100
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
# Git ignores this folder.
work=$root/build/encryption/timing
mkdir -p "$work"
docker build --quiet -t discord-rt-qemu "$root/toolchain/encryption/qemu"
"$root/toolchain/run.sh" bazel build //tests/timing:timing
"$root/toolchain/run.sh" cat bazel-bin/tests/timing/timing > "$work/timing"
chmod +x "$work/timing"
cp "$root/toolchain/encryption/qemu/compare.py" "$work/"
# Docker's usual rules forbid a program to turn off random addresses.
exec docker run --rm --init --network none --security-opt seccomp=unconfined -e WORKERS="${WORKERS:-6}" -v "$work:/w" discord-rt-qemu python3 -I /w/compare.py /w/timing "${1:-20}"
