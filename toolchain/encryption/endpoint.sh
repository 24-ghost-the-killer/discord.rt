#!/bin/bash
# Attacks a bot that has a server of its own, in containers without a network: with large requests while it has little memory, and with
# many connections while it may have few threads. The bot has to be there afterwards.
#
#   toolchain/encryption/endpoint.sh
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
# Git ignores this folder.
work=$root/build/encryption/endpoint
mkdir -p "$work"
"$root/toolchain/run.sh" bazel build //tests/endpoint:bot
"$root/toolchain/run.sh" cat bazel-bin/tests/endpoint/bot > "$work/bot"
chmod +x "$work/bot"
cp "$root/toolchain/encryption/endpoint.py" "$work/"
attack() {
  local limits=$1
  shift
  # The same image as for the bot, which has Python.
  docker run --detach --init --name discord-rt-endpoint --platform linux/amd64 --network none $limits -v "$work:/w:ro" discord-rt-toolchain /w/bot 127.0.0.1:8080 > /dev/null
  local result=0
  docker run --rm --platform linux/amd64 --network container:discord-rt-endpoint -v "$work:/w:ro" discord-rt-toolchain timeout 100 python3 -I /w/endpoint.py "$@" || result=$?
  docker inspect discord-rt-endpoint --format "$limits, $*: running {{.State.Running}}, status {{.State.ExitCode}}"
  docker rm --force discord-rt-endpoint > /dev/null
  return $result
}
attack '--memory 512m --memory-swap 512m' large 200
attack '--memory 512m --pids-limit 60' silent 100
