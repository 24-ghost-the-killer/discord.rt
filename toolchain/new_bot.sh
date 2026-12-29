#!/bin/bash
# Makes a project for a new bot, with two commands and a test.
#
#   toolchain/new_bot.sh ../my_bot            uses the newest release of discord.rt
#   toolchain/new_bot.sh --local ../my_bot    uses this folder, for work on discord.rt itself
#
# The project gets bot.sh, or bot.bat on Windows. There, new_bot.bat runs this in a container with --windows.
# The folder's name is the bot's name, and there must be nothing in it.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
stop() { echo "$1" >&2; exit 1; }

is_windows=
case $(uname -s) in MINGW* | MSYS* | CYGWIN*) is_windows=yes ;; esac
[ "${1:-}" = --windows ] && { is_windows=yes; shift; }
is_local=
[ "${1:-}" = --local ] && { is_local=yes; shift; }
[ -z "$is_local$is_windows" ] || [ "$is_local" != "$is_windows" ] || stop "--local doesn't work on Windows."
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
  remote=https://github.com/discord-rt/discord.rt.git
  # A tag can be moved to other code later, and a commit can't. Without git or a network, it stays with the tag.
  commit=$(git ls-remote "$remote" "refs/tags/v$version^{}" 2> /dev/null | cut -f 1) || true
  if [[ $commit =~ ^[0-9a-f]{40}$ ]]; then
    pin="commit = \"$commit\",  # v$version"
  else
    pin="tag = \"v$version\","
  fi
  source=$'git_override(\n    module_name = "discord_rt",\n    remote = "'"$remote"$'",\n    '"$pin"$'\n)'
fi

script=bot.sh
[ -z "$is_windows" ] || script=bot.bat
mkdir -p "$folder/src"
for path in MODULE.bazel BUILD.bazel README.md $script src/main.rt src/lib.rt src/tests.rt gitignore env bazelrc; do
  # These three have names that would work here too.
  case $path in gitignore | env | bazelrc) to=.$path ;; *) to=$path ;; esac
  text=$(cat "$root/toolchain/template/$path")
  text=${text//DISCORD_RT/$source}
  text=${text//MOUNT/$mount}
  [ -z "$is_windows" ] || text=${text//.\/bot.sh/.\\bot.bat}
  # The name of the variable for the token isn't the bot's name, and this leaves it alone.
  printf '%s\n' "${text//NAME/$name}" > "$folder/$to"
done
cp "$root/.bazelversion" "$folder/.bazelversion"
cp "$folder/.env" "$folder/.env.example"
chmod 600 "$folder/.env"
[ -n "$is_windows" ] || chmod +x "$folder/bot.sh"

run=./$script
[ -z "$is_windows" ] || run=".\\$script"
echo "The bot is in $folder. Next:"
echo "  cd $folder"
echo "  $run test    # needs no token. The first time takes some minutes"
echo "  $run run     # after you put the token in .env"
