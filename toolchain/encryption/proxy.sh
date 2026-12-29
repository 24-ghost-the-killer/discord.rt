#!/bin/bash
# Puts the bot of tests/endpoint behind real proxies, nginx and Caddy, with the settings of docs/HTTP.md. Then Node calls it as
# Discord does, over HTTPS, and as strangers do. All of them are in a network that leads nowhere else.
#
#   toolchain/encryption/proxy.sh
set -euo pipefail
nginx=nginx:1.30.9-alpine@sha256:83cc137be6094da4a311e2882a048eb15d463ff06250f4c05dd611d27468bdce
caddy=caddy:2.11.9-alpine@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0
node=node:22-trixie-slim@sha256:45721e27b64d8e502e2f73c1662ecc4ec1e21da6c750402cbff7b508b4e42298
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
# Git ignores this folder.
work=$root/build/encryption/proxy
mkdir -p "$work"
"$root/toolchain/run.sh" bazel build //tests/endpoint:bot
"$root/toolchain/run.sh" cat bazel-bin/tests/endpoint/bot > "$work/bot"
chmod +x "$work/bot"
cp "$here/proxy.mjs" "$work/"

# The part between the marks of each proxy is what the guide says, but for the address of the bot.
sed -n '/^bot.example.com {$/,/^}$/p' "$root/docs/HTTP.md" | sed 's/127.0.0.1:8080/bot:8080/; s/^}$/    tls internal\n}/' > "$work/Caddyfile"
{
  echo 'events {}'
  echo 'http { server { listen 443 ssl; http2 on; server_name bot.example.com;'
  echo 'ssl_certificate /w/cert.pem; ssl_certificate_key /w/key.pem;'
  sed -n '/^location \/ {$/,/^}$/p' "$root/docs/HTTP.md" | sed 's/127.0.0.1:8080/bot:8080/'
  echo '} }'
} > "$work/nginx.conf"
grep -q 'reverse_proxy bot:8080' "$work/Caddyfile" && grep -q 'proxy_pass http://bot:8080;' "$work/nginx.conf" || { echo "docs/HTTP.md looks different now"; exit 1; }
docker run --rm --platform linux/amd64 -v "$work:/w" discord-rt-toolchain openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
  -keyout /w/key.pem -out /w/cert.pem -days 2 -subj /CN=bot.example.com 2> /dev/null

net=discord-rt-proxy
stop() { docker rm --force $net-bot $net-nginx $net-caddy > /dev/null 2>&1 || true; docker network rm $net > /dev/null 2>&1 || true; }
trap stop EXIT
stop
docker network create --internal $net > /dev/null
docker run --detach --init --name $net-bot --network $net --network-alias bot --platform linux/amd64 --memory 512m -v "$work:/w:ro" discord-rt-toolchain /w/bot 0.0.0.0:8080 > /dev/null
docker run --detach --name $net-nginx --network $net --network-alias nginx -v "$work:/w:ro" $nginx nginx -c /w/nginx.conf -g 'daemon off;' > /dev/null
docker run --detach --name $net-caddy --network $net --network-alias caddy -v "$work:/w:ro" $caddy caddy run --config /w/Caddyfile --adapter caddyfile > /dev/null
result=0
for proxy in nginx caddy; do
  docker run --rm --platform linux/amd64 --network $net -v "$work:/w:ro" $node timeout 120 node /w/proxy.mjs $proxy || result=1
done
docker inspect $net-bot --format 'the bot: running {{.State.Running}}, status {{.State.ExitCode}}'
[ $result = 0 ] || { docker logs $net-nginx 2>&1 | tail -5; docker logs $net-caddy 2>&1 | tail -5; docker logs $net-bot 2>&1 | tail -5; }
exit $result
