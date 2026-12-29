#!/bin/bash
# Unpacks the 12 official files of Opus (RFC 8251), and compares each sample with the reference: the source code in RFC 6716 with the
# changes of RFC 8251, in the version that uses whole numbers only. Then the reference's own `opus_compare` says whether it is as near
# to the official result as the standard wants. Newer versions of libopus round a little differently, so they give other samples.
#
#   toolchain/encryption/opus.sh
set -euo pipefail
rfc_hash=41caac5240a4a22661efd0031d5b7aee48f3c0bde3b2cdcee8165932e485f98c
# The standard names the SHA-1 of these two, 86a92722... and 029e3aa8..., and they have it.
source_hash=2282d2aa4677562fce0602849e9be3df760edc14a08b39fa0cb7c861f8c7fd39
changes_hash=2b06d9a981b1feeb98348d981c1e326658f842fff9abc0cf6afbd62a916b1f02
vectors_hash=6b26a22f9ba87b2b836906a9bb7afec5f8e54d49553b1200382520ee6fedfa55
golang=golang@sha256:0265811751813d84b20ece57dc7af6c2f9832595c5e8dc3d138f05aca9f9bf28
root=$(cd "$(dirname "$0")/../.." && pwd)
# Git ignores this folder. Nothing of what comes there is a part of the repository.
work=$root/build/encryption/opus
mkdir -p "$work"
cd "$work"
get() { [ -f "$1" ] || curl -fsSL --retry 5 --retry-all-errors -o "$1" "$2"; echo "$3  $1" | shasum -a 256 --check --quiet; }
get rfc6716.txt https://www.rfc-editor.org/rfc/rfc6716.txt $rfc_hash
get update.patch https://www.ietf.org/proceedings/98/slides/materials-98-codec-opus-update-00.patch $changes_hash
# The source code is in the text of the standard.
grep '^   ###' rfc6716.txt | sed -e 's/^...###//' | base64 -d > opus-rfc6716.tar.gz
echo "$source_hash  opus-rfc6716.tar.gz" | shasum -a 256 --check --quiet
get vectors.tar.gz https://opus-codec.org/static/testvectors/opus_testvectors-rfc8251.tar.gz $vectors_hash
[ -d opus_newvectors ] || tar xzf vectors.tar.gz
"$root/toolchain/run.sh" bazel build //tests/opus:unpack
"$root/toolchain/run.sh" cat bazel-bin/tests/opus/unpack > unpack
chmod +x unpack
# This image is there for bogo.sh too, and has a compiler for C.
docker run --rm --platform linux/amd64 --network none -v "$work:/w" $golang bash -c "
  set -e
  [ -x /w/opus_demo ] || {
    mkdir /tmp/b && cd /tmp/b && tar xzf /w/opus-rfc6716.tar.gz --strip-components 1
    git apply /w/update.patch
    make -j4 FIXED_POINT=1 opus_demo opus_compare > /tmp/said 2>&1 || { tail -20 /tmp/said; exit 1; }
    cp opus_demo opus_compare /w/
  }"
docker run --rm --platform linux/amd64 --network none -v "$work:/w" $golang bash -c '
  one() {
    in=/w/opus_newvectors/testvector$1
    /tmp/x/unpack < $in.bit > /tmp/$1.ours 2> /tmp/$1.said
    /w/opus_demo -d 48000 2 $in.bit /tmp/$1.theirs > /dev/null 2>&1
    same="ANOTHER SOUND"; cmp -s /tmp/$1.ours /tmp/$1.theirs && same="the same as the reference"
    near=$(/w/opus_compare -s $in.dec /tmp/$1.ours 2>&1 | grep -oE "PASSES|FAILS")
    echo "$1: $(cat /tmp/$1.said | cut -d, -f1-3), $same, official test $near"
  }
  export -f one
  mkdir /tmp/x && cp /w/unpack /tmp/x/
  seq -w 1 12 | xargs -P 4 -I N bash -c "one N" | sort | tee /tmp/all
  [ $(grep -c " 0 with another end, 0 broken, the same as the reference, official test PASSES" /tmp/all) = 12 ]'
