#!/bin/bash
# Tests, builds and starts the bot. It needs Docker, and the compiler that `toolchain/install.sh` of discord.rt installs.
#
#   ./bot.sh test     runs the tests, which need no token
#   ./bot.sh build    makes the program build/NAME, for x86-64 Linux
#   ./bot.sh run      builds the bot, and starts it with the token in .env. Ctrl-C stops it
#   ./bot.sh clean    stops the container that builds
set -euo pipefail
cd "$(dirname "$0")"
builder=NAME-build

if [ "${1:-}" = clean ]; then
  docker rm --force "$builder" > /dev/null 2>&1 || true
  exit 0
fi
docker info > /dev/null 2>&1 || { echo "Docker isn't running. Start it, and try again."; exit 1; }
docker volume inspect rattle-toolchain > /dev/null 2>&1 || { echo "Run toolchain/install.sh of discord.rt first."; exit 1; }

# The container stays, so that the next build is quick.
in_container() {
  if [ -z "$(docker ps --quiet --filter "name=^$builder\$")" ]; then
    docker run --detach --rm --init --name "$builder" --platform linux/amd64 --memory "${MEMORY:-11g}" \
      -v rattle-toolchain:/rattle:ro -v NAME-cache:/root/.cache -v "$PWD:/work"MOUNT discord-rt-toolchain \
      sh -c "echo 'common --override_module=rattle=/rattle/rattle' > /etc/bazel.bazelrc && exec sleep infinity" > /dev/null
  fi
  docker exec "$builder" "$@"
}

build() {
  in_container bazel build --color=no --curses=no --noshow_progress //:NAME
  in_container bash -c 'mkdir -p build && cp -fL "$(bazel info bazel-bin 2> /dev/null)/NAME" build/NAME'
}

case "${1:-}" in
  test) in_container bazel test --color=no --curses=no --noshow_progress --test_output=errors //:bot_test ;;
  build) build ;;
  run)
    if ! grep -qE "^DISCORD_TOKEN=[^[:space:]\"']+$" .env; then
      echo "Put your bot's token in .env first, as DISCORD_TOKEN=... with no quotes and no spaces."
      exit 1
    fi
    build
    terminal=()
    [ -t 0 ] && [ -t 1 ] && terminal=(--interactive --tty)
    exec docker run --rm --init --name NAME --platform linux/amd64 --memory 512m ${terminal[@]+"${terminal[@]}"} \
      --env-file .env -v "$PWD/build/NAME:/bot:ro" discord-rt-toolchain /bot
    ;;
  *) sed -n '2,7s/^# \{0,1\}//p' "$0"; exit 2 ;;
esac
