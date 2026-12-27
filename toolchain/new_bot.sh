#!/bin/bash
# Makes a project for a new bot, with two commands and a test.
#
#   toolchain/new_bot.sh ../my_bot            uses the newest release of discord.rt
#   toolchain/new_bot.sh --local ../my_bot    uses this folder, for work on discord.rt itself
#
# The folder's name is the bot's name, and there must be nothing in it.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
stop() { echo "$1" >&2; exit 1; }

is_local=
[ "${1:-}" = --local ] && { is_local=yes; shift; }
[ $# = 1 ] || stop "usage: toolchain/new_bot.sh [--local] FOLDER"
folder=${1%/}
name=$(basename "$folder")
# It is also the name of a crate and of a container.
[[ $name =~ ^[a-z][a-z0-9_]{1,30}$ ]] || stop "The name of the folder may only have small letters, digits and _, and starts with a letter."
case $name in bot | bot_test | discord_rt | discord_mock | rattle | std | core) stop "$name is the name of something else in the project." ;; esac
[ ! -e "$folder" ] || [ -z "$(ls -A "$folder")" ] || stop "$folder isn't empty."

if [ -n "$is_local" ]; then
  source=$'local_path_override(\n    module_name = "discord_rt",\n    path = "/discord_rt",\n)'
  mount=" -v \"$root:/discord_rt:ro\""
else
  mount=
  version=$(sed -n 's/^    version = "\(.*\)",$/\1/p' "$root/MODULE.bazel")
  source=$'git_override(\n    module_name = "discord_rt",\n    remote = "https://github.com/24-ghost-the-killer/discord.rt.git",\n    tag = "v'"$version"$'",\n)'
fi

mkdir -p "$folder/src"
for path in MODULE.bazel BUILD.bazel README.md bot.sh src/main.rt src/lib.rt src/tests.rt gitignore env bazelrc; do
  # These three have names that would work here too.
  case $path in gitignore | env | bazelrc) to=.$path ;; *) to=$path ;; esac
  text=$(cat "$root/toolchain/template/$path")
  text=${text//DISCORD_RT/$source}
  text=${text//MOUNT/$mount}
  # The name of the variable for the token isn't the bot's name, and this leaves it alone.
  printf '%s\n' "${text//NAME/$name}" > "$folder/$to"
done
cp "$root/.bazelversion" "$folder/.bazelversion"
cp "$folder/.env" "$folder/.env.example"
chmod 600 "$folder/.env"
chmod +x "$folder/bot.sh"

echo "The bot is in $folder. Next:"
echo "  cd $folder"
echo "  ./bot.sh test    # needs no token. The first time takes some minutes"
echo "  ./bot.sh run     # after you put the token in .env"
