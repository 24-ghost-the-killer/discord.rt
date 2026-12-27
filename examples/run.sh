#!/bin/bash
# Builds an example bot and starts it with the token from bot/.env. Ctrl-C stops it.
#
#   examples/run.sh ping
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
name=${1:-bot}
[ -f "$here/$name/src/main.rt" ] || { echo "There is no example called $name."; exit 1; }

# Another file can hold the token, as in: ENV_FILE=~/secrets/bot.env examples/run.sh ping
env=${ENV_FILE:-$here/bot/.env}
[ -f "$env" ] || { cp "$here/bot/.env.example" "$env"; chmod 600 "$env"; }
if ! grep -qE "^DISCORD_TOKEN=[^[:space:]\"']+$" "$env"; then
  echo "Put your bot's token in $env first, as DISCORD_TOKEN=... with no quotes and no spaces."
  echo "$here/bot/README.md says where to get one."
  exit 1
fi
docker info > /dev/null 2>&1 || { echo "Docker isn't running. Start it, and try again."; exit 1; }
docker volume inspect rattle-toolchain > /dev/null 2>&1 || "$root/toolchain/install.sh"
if [ -n "$(docker ps --quiet --filter name='^discord-rt-bot$')" ]; then
  echo "An example is already running. Stop it with: docker stop discord-rt-bot"
  exit 1
fi

echo "Building $name..."
"$root/toolchain/run.sh" bazel build --color=no --curses=no --noshow_progress "//examples/$name"
"$root/toolchain/run.sh" bash -c 'mkdir -p build && cp -fL "bazel-bin/examples/$1/$1" "build/$1"' _ "$name"

# `/testall` writes its report here.
mkdir -p "$root/build/report"
version=$(git -C "$root" describe --tags --always --dirty 2> /dev/null || echo unknown)

echo "Starting it. Ctrl-C stops it."
terminal=()
[ -t 0 ] && [ -t 1 ] && terminal=(--interactive --tty)
exec docker run --rm --init --name discord-rt-bot --platform linux/amd64 --memory 512m \
  ${terminal[@]+"${terminal[@]}"} --env-file "$env" \
  --env LIBRARY_VERSION="$version" --env REPORT_FILE="$root/build/report/report.md" \
  -v "$root/build/$name:/bot:ro" -v "$root/build/report:/report" discord-rt-toolchain /bot
