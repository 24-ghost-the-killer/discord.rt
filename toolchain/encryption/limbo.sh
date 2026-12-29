#!/bin/bash
# Compares which certificates library/tls takes with x509-limbo, a collection of 9,800 good and bad chains. It takes about a minute. The
# cases stay out of this repository. toolchain/encryption/limbo/reasons.json says why each disagreement is all right.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
commit=815c1fbd1e84768bfb7d4b830f358a3e234a0901
hash=5251fb2c621b3d3e46fb2ed618ee4a93097751479eb2d234306d487d99fac540
# Git ignores this folder.
work=$root/build/encryption/limbo
mkdir -p "$work"
if [ ! -e "$work/limbo.json" ]; then
  curl -sfL -o "$work/new" "https://raw.githubusercontent.com/C2SP/x509-limbo/$commit/limbo.json"
  echo "$hash  $work/new" | shasum -a 256 -c
  mv "$work/new" "$work/limbo.json"
fi
python3 -I "$root/toolchain/encryption/limbo/limbo.py" write "$work/limbo.json" "$work/cases.tsv"
"$root/toolchain/run.sh" bazel build //tests/limbo:limbo
"$root/toolchain/run.sh" bash -c 'bazel-bin/tests/limbo/limbo < build/encryption/limbo/cases.tsv' > "$work/results.tsv"
python3 -I "$root/toolchain/encryption/limbo/limbo.py" compare "$work/results.tsv" "$root/toolchain/encryption/limbo/reasons.json"
