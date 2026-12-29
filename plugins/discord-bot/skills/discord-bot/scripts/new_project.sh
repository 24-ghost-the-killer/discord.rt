#!/bin/bash
# Makes a new project for a Discord bot from the template.
#
#   new_project.sh FOLDER [NAME]     NAME is the folder's name if it is left out
#
# The project gets run.sh, or run.bat on Windows. The folder may exist if it is empty. Nothing is ever overwritten.
set -euo pipefail
folder=${1:?Which folder?}
name=${2:-$(basename "$folder")}
template="$(cd "$(dirname "$0")/.." && pwd)/assets/template"

if ! [[ $name =~ ^[a-z][a-z0-9_]*$ ]] || [ "$name" = bot ]; then
  echo "The name can have small letters, numbers and _, starts with a letter, and isn't \"bot\": $name"
  exit 2
fi
if [ -e "$folder" ] && { [ ! -d "$folder" ] || [ -n "$(ls -A "$folder")" ]; }; then
  echo "$folder has something in it already."
  exit 1
fi
case $(uname -s) in MINGW* | MSYS* | CYGWIN*) script=run.bat ;; *) script=run.sh ;; esac
# A tag can be moved to other code later, and a commit can't. Without git or a network, it stays with the tag.
tag=$(sed -n 's/^    tag = "\(.*\)",$/\1/p' "$template/MODULE.bazel")
commit=$(git ls-remote https://github.com/discord-rt/discord.rt.git "refs/tags/$tag^{}" 2> /dev/null | cut -f 1) || true
mkdir -p "$folder/src/commands" "$folder/src/tests"
for path in MODULE.bazel BUILD.bazel README.md $script bazelversion gitignore env \
  src/{main,lib,commands,events,tests}.rt src/{commands,tests}/ping.rt; do
  # These names would do something here too, so the template has them without the dot.
  case $path in bazelversion | gitignore | env) to=.$path ;; *) to=$path ;; esac
  text=$(cat "$template/$path")
  [ $script = run.sh ] || text=${text//.\/run.sh/.\\run.bat}
  if [ "$path" = MODULE.bazel ] && [[ $commit =~ ^[0-9a-f]{40}$ ]]; then
    text=${text/tag = \"$tag\",/commit = \"$commit\",  # $tag}
  fi
  printf '%s\n' "${text//NAME/$name}" > "$folder/$to"
done
[ $script = run.bat ] || chmod +x "$folder/run.sh"
chmod 600 "$folder/.env"
echo "Made $folder"
