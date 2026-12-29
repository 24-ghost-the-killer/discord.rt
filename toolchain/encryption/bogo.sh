#!/bin/bash
# Lets BoGo, the tests of BoringSSL, attack library/tls. It plays servers that break the rules of TLS in thousands of ways. It takes a few
# minutes. Only the first part has a network, and the tests themselves stay in a container without one.
#
#   toolchain/encryption/bogo.sh                       all tests
#   toolchain/encryption/bogo.sh 'KeyUpdate*;*TLS13*'  some of them
#
# It skips what this library leaves out, such as servers and AES. bogo.json names every other test that doesn't pass, with its reason.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
commit=f24cd3cd5e22fcfda0080cfe2da127db5b26e8d3
golang=golang@sha256:0265811751813d84b20ece57dc7af6c2f9832595c5e8dc3d138f05aca9f9bf28
debian=debian@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
# Git ignores this folder. BoringSSL never becomes a part of this repository.
work=$root/build/encryption/bogo
mkdir -p "$work/out" "$work/go"

if [ ! -e "$work/out/runner" ]; then
  # The commit's own hash covers every file, and go.sum has the hashes of all modules.
  git init --quiet "$work/boringssl"
  cd "$work/boringssl"
  git fetch --quiet --depth 1 --filter=blob:none https://boringssl.googlesource.com/boringssl "$commit"
  git sparse-checkout set --no-cone /go.mod /go.sum /LICENSE /ssl/test/ /crypto/hpke/ /pki/testdata/ '/util/**/*.go' /util/testresult/
  git checkout --quiet "$commit"
  docker run --rm -v "$work:/b" -v "$work/go:/go" -w /b/boringssl/ssl/test/runner \
    -e GOFLAGS=-mod=readonly -e GOTOOLCHAIN=local -e GOOS=linux -e GOARCH=amd64 -e CGO_ENABLED=0 -e GOCACHE=/go/cache \
    "$golang" go test -c -o /b/out/runner .
fi
"$root/toolchain/run.sh" bazel build //tests/tls:peer
"$root/toolchain/run.sh" cat bazel-bin/tests/tls/peer > "$work/out/peer"
chmod +x "$work/out/peer"
cp "$root/toolchain/encryption/bogo.json" "$work/out/"
docker run --rm --init --network none --sysctl net.ipv6.conf.lo.disable_ipv6=0 --platform linux/amd64 -v "$work:/b" -w /b/boringssl/ssl/test/runner \
  "$debian" /b/out/runner -test.timeout 60m -shim-path /b/out/peer -shim-config /b/out/bogo.json -loose-errors -allow-unimplemented \
  -num-workers "${WORKERS:-8}" -json-output /b/out/result.json -test "${1:-*}" | tr '\r' '\n' | grep -v '^UNIMPLEMENTED\|^[0-9]*/[0-9]*/' || true
python3 -I - "$work/out/result.json" <<'P'
import collections, json, sys
tests = json.load(open(sys.argv[1]))['tests']
count = collections.Counter(it['actual'] for it in tests.values())
print(dict(count))
# Without any that pass, the client never got as far as a connection.
sys.exit(0 if count['PASS'] > 0 and set(count) <= {'PASS', 'SKIP'} else 1)
P
