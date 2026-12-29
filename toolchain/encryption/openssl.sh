#!/bin/bash
# Lets servers of OpenSSL greet library/tls: good and bad certificates, other ciphers, key updates, and random messages. It takes about a
# minute, and everything stays in the toolchain's container. Its OpenSSL is Debian's.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
"$root/toolchain/run.sh" bazel build //tests/tls:peer
exec "$root/toolchain/run.sh" python3 toolchain/encryption/openssl.py /work/bazel-bin/tests/tls/peer "$@"
