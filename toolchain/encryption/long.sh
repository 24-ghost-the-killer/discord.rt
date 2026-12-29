#!/bin/bash
# Lets two bots work on a pretend Discord for hours, in containers without a network, and says whether they take ever more memory,
# threads or connections. One has events, commands, requests and a server of its own, and the other goes in and out of calls.
#
#   toolchain/encryption/long.sh [HOURS]
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
seconds=$((${1:-3} * 3600))
# Git ignores this folder.
work=$root/build/encryption/long
mkdir -p "$work"
"$root/toolchain/run.sh" bazel build //tests/long:soak
"$root/toolchain/run.sh" cat bazel-bin/tests/long/soak > "$work/soak"
chmod +x "$work/soak"
trap 'docker rm --force discord-rt-texts discord-rt-calls > /dev/null 2>&1 || true' EXIT
for kind in texts calls; do
  docker run --detach --init --name discord-rt-$kind --platform linux/amd64 --network none --memory 1g -v "$work:/w:ro" discord-rt-toolchain \
    /w/soak $kind $seconds > /dev/null
done
result=0
for kind in texts calls; do
  status=$(docker wait discord-rt-$kind)
  docker logs discord-rt-$kind > "$work/$kind.txt" 2>&1
  echo "$kind, status $status:"
  tail -3 "$work/$kind.txt"
  [ "$status" = 0 ] || result=1
done
exit $result
