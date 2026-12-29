#!/bin/bash
# Attacks a bot that has a server of its own, and a LimitServer, in containers without a network: with large requests while it has little memory, and with
# many connections while it may have few threads. Both have to be there afterwards.
#
#   toolchain/encryption/endpoint.sh
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
# Git ignores this folder.
work=$root/build/encryption/endpoint
mkdir -p "$work"
"$root/toolchain/run.sh" bazel build //tests/endpoint:bot //tests/limit_server:server
"$root/toolchain/run.sh" cat bazel-bin/tests/endpoint/bot > "$work/bot"
"$root/toolchain/run.sh" cat bazel-bin/tests/limit_server/server > "$work/server"
chmod +x "$work/bot" "$work/server"
cp "$root/toolchain/encryption/endpoint.py" "$work/"
attack() {
  local program=$1 limits=$2
  shift 2
  # The same image as for the bot, which has Python.
  docker run --detach --init --name discord-rt-endpoint --platform linux/amd64 --network none $limits -v "$work:/w:ro" discord-rt-toolchain /w/$program 127.0.0.1:8080 > /dev/null
  local result=0
  docker run --rm --platform linux/amd64 --network container:discord-rt-endpoint -v "$work:/w:ro" discord-rt-toolchain timeout 100 python3 -I /w/endpoint.py "$program" "$@" || result=$?
  docker inspect discord-rt-endpoint --format "$program, $limits, $*: running {{.State.Running}}, status {{.State.ExitCode}}"
  docker rm --force discord-rt-endpoint > /dev/null
  return $result
}
attack bot '--memory 512m --memory-swap 512m' large 200
attack bot '--memory 512m --pids-limit 60' silent 100
attack server '--memory 512m --pids-limit 60' silent 100
