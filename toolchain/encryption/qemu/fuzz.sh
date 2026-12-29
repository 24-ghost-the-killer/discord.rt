#!/bin/bash
# Runs in the container. A panic ends the program with a signal, which counts as a crash, and more than 5 seconds as a hang.
seconds=$1
shift
# Only the code of the parsers counts. The rest depends on the inputs before, such as where the heap has room.
for program in afl input; do
  {
    readelf -h /w/$program | awk '/Entry point/ { print $NF }'
    nm -S --defined-only /w/$program | awk '$3 ~ /[tTwW]/ && $4 ~ /^_?(tls|mls|dave|voice|json|http|websocket|opus|mp3|discord_rt)(::|[0-9])|(tls|mls|dave|voice|json|http|websocket|opus|mp3|discord_rt)::/ { printf "%s %x\n", $1, strtonum("0x" $1) + strtonum("0x" $2) }'
  } > /w/$program.parts
done
export AFL_NO_UI=1 AFL_SKIP_BIN_CHECK=1 AFL_SKIP_CPUFREQ=1 AFL_NO_AFFINITY=1 AFL_I_DONT_CARE_ABOUT_MISSING_CRASHES=1 seconds
one() {
  program=afl
  case $1 in json | response | request | frames | opus | mp3) program=input ;; esac
  rm -rf "/tmp/$1" "/w/out/$1"
  afl-fuzz -V "$seconds" -t 5000 -m none -i "/w/seeds/$1" -o "/tmp/$1" -- /server "/w/$program" "$1" @@ > "/tmp/$1.log" 2>&1 || tail -5 "/tmp/$1.log"
  mkdir -p /w/out && cp -r "/tmp/$1" "/w/out/$1"
  awk -v part="$1" -F ' *: *' '{ it[$1] = $2 } END { printf "%-12s %s runs, %s a second, %s inputs with a new way, %s ways, stability %s, %s crashes, %s hangs\n",
    part, it["execs_done"], it["execs_per_sec"], it["corpus_count"], it["edges_found"], it["stability"], it["saved_crashes"], it["saved_hangs"] }' "/tmp/$1/default/fuzzer_stats"
}
export -f one
printf '%s\n' "$@" | xargs -P "$WORKERS" -I{} bash -c 'one {}'
if compgen -G '/w/out/*/default/crashes/id*' || compgen -G '/w/out/*/default/hangs/id*'; then exit 1; fi
