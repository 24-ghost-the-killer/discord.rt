#!/bin/bash
# Makes the website with the documents and all public types and functions, in build/site.
#
#   toolchain/website.sh && open build/site/index.html
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p build
# Pages of things that are gone have to go too.
rm -rf build/site
mkdir build/site
documents=(README.md docs/{SETUP,GUIDE,FRAMEWORK,COMPONENTS,CACHE,TESTING,HTTP,LARGE_BOTS,HOSTING,TUNNEL,TLS,API,PARITY,STABILITY,STRUCTURE,PROOFS,UPGRADING_RATTLE,VOICE,VOICE_PLAN}.md
  examples/README.md examples/bot/README.md CHANGELOG.md SECURITY.md CONTRIBUTING.md)
for document in docs/*.md; do
  case " ${documents[*]} " in *" $document "*) ;; *) echo "$document is missing in toolchain/website.sh"; exit 1 ;; esac
done
# No path has a space in it.
code=$(find library/{discord_rt,discord_voice,discord_mock,json,permissions}/src -name '*.rt' | grep -v /tests | sort)
toolchain/run.sh bash -c 'bazel build --color=no --curses=no --noshow_progress --ui_event_filters=-info,-stdout,-stderr //website &&
  mkdir -p build && cp -fL bazel-bin/website/website build/website'
toolchain/run.sh build/website build/site "${documents[@]}" $code
