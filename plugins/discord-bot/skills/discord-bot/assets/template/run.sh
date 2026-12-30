#!/bin/bash
# Builds, tests and starts the bot. It needs Docker, and Rattle's compiler from discord.rt.
#
#   ./run.sh          builds the bot if something changed, and starts it with the token in .env. Ctrl-C stops it
#   ./run.sh always   the same, but in the background, and again after a crash. docker stop NAME ends it
#   ./run.sh test     runs the tests, which need no token
#   ./run.sh build    only builds it
#   ./run.sh stop     stops the build container, which otherwise stays so that the next build is quick
set -euo pipefail
cd "$(dirname "$0")"

if [ "${1:-}" = stop ]; then
  docker stop NAME-build > /dev/null 2>&1 || true
  exit 0
fi
docker info > /dev/null 2>&1 || { echo "Docker isn't running. Start it, and try again."; exit 1; }
if ! docker volume inspect rattle-toolchain > /dev/null 2>&1 || ! docker image inspect discord-rt-toolchain > /dev/null 2>&1; then
  echo "Rattle's compiler is missing. Step 1 of this page installs it:"
  echo "https://github.com/discord-rt/discord.rt/blob/main/docs/SETUP.md"
  exit 1
fi

in_container() {
  if [ -z "$(docker ps --quiet --filter 'name=^NAME-build$')" ]; then
    docker run --detach --rm --init --name NAME-build --platform linux/amd64 \
      -v rattle-toolchain:/rattle:ro -v NAME-cache:/root/.cache -v "$PWD:/work" discord-rt-toolchain \
      sh -c "echo 'common --override_module=rattle=/rattle/rattle' > /etc/bazel.bazelrc && exec sleep infinity" > /dev/null
  fi
  docker exec NAME-build "$@"
}

build() {
  mkdir -p build
  if [ -e build/built ] && [ -z "$(find MODULE.bazel BUILD.bazel .bazelversion src -newer build/built)" ]; then
    return
  fi
  touch build/started
  in_container bazel build --experimental_convenience_symlinks=ignore --color=no --curses=no --noshow_progress //:NAME
  in_container bash -c 'cp -fL "$(bazel info bazel-bin 2> /dev/null)/NAME" build/NAME'
  mv build/started build/built
}

case "${1:-}" in
  test)
    in_container bazel test --experimental_convenience_symlinks=ignore --build_tests_only --color=no --curses=no \
      --noshow_progress --test_output=errors //:bot_test
    in_container bash -c 'grep -E "^ok|passed, " "$(bazel info bazel-testlogs 2> /dev/null)/bot_test/test.log"'
    ;;
  build) build ;;
  "" | always)
    if ! grep -qE "^DISCORD_TOKEN=[^[:space:]\"']+$" .env; then
      echo "Put your bot's token in .env first, as DISCORD_TOKEN=... with no quotes and no spaces."
      exit 1
    fi
    if [ -n "$(docker ps --quiet --filter 'name=^NAME$')" ]; then
      echo "The bot is running already. docker stop NAME ends it."
      exit 1
    fi
    build
    mkdir -p data
    # One that ran in the background before and has ended still has the name.
    docker rm NAME > /dev/null 2>&1 || true
    # Discord allows 1000 logins a day, so the bot doesn't start again without an end.
    how=(--rm)
    [ -t 0 ] && [ -t 1 ] && how+=(--interactive --tty)
    if [ "${1:-}" = always ]; then
      how=(--detach --restart on-failure:10 --ulimit core=0)
    fi
    # What the bot keeps goes in the folder data. The name stops you from starting the same bot twice.
    exec docker run "${how[@]}" --init --name NAME --platform linux/amd64 --memory 512m \
      --user "$(id -u):$(id -g)" --env-file .env -v "$PWD/build/NAME:/bot:ro" -v "$PWD/data:/data" discord-rt-toolchain /bot
    ;;
  *) sed -n '2,8s/^# \{0,1\}//p' "$0"; exit 2 ;;
esac
