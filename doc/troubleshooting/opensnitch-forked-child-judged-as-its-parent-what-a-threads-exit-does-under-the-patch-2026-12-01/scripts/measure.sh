#!/usr/bin/env bash
# measure.sh: runs one arm of the thread-exit measurement.
#
# usage: measure.sh <stock|patched> [outdir]
#
#   stock    the kernel program as a1353848 writes it
#   patched  the same file with the record's patch applied
#
# It needs, on the machine it runs on:
#   /root/os-stock             a checkout of evilsocket/opensnitch at a1353848
#   /root/a1353848.patch       the record's patch
#   /usr/local/bin/opensnitchd the daemon built from that checkout
#   this folder at /tmp/threadexit, with bin/a-thread-exits and table-key.py
#
# It starts a listener and, for each of the two shapes, a daemon of its own:
#   thread  a second thread is made and ends while the process lives
#   single  no second thread at all; the process ends and that is the only exit
#
# It writes the readings it can take while the run goes (the table, the probe's
# own words) to <outdir>/measurements.txt, the two daemons' logs to
# <outdir>/daemon-<shape>.plain, and the line numbers at which each step ended
# to <outdir>/offsets-<shape>.txt.  What the daemon's log says is read from
# those saved logs afterwards, by its own fields, and not by a search made
# while the run is going.
set -uo pipefail
arm=${1:?usage: measure.sh <stock|patched> [outdir]}
dir=/tmp/threadexit
out=${2:-$dir/out-$arm}
tree=/root/os-stock
patch=/root/a1353848.patch
port=18080
log=$out/daemon.log
probe=$dir/bin/a-thread-exits
readings=$out/measurements.txt

mkdir -p "$out"
: > "$readings"
exec >> "$readings" 2>&1

say() { printf '%s\n' "$*"; }

# What: the object this arm runs, put in place where the daemon loads it.
# Why: the two arms differ in that object alone, so the reading names it.
say "=== arm $arm"
bash "$dir/scripts/kernel-program.sh" "$tree" "$arm" "$patch" || { say "the kernel programs did not build"; exit 2; }
sha256sum /usr/lib/opensnitchd/ebpf/opensnitch-procs.o
say "uname: $(uname -r)"

# What: the listener both connections go to.
# Why: without one a connect fails with ECONNREFUSED whatever the daemon judged.
: > "$dir/listener.log"
python3 "$dir/scripts/listener.py" "$port" >> "$dir/listener.log" 2>&1 &
listener=$!
sleep 1

start_daemon() {
    : > "$log"
    /usr/local/bin/opensnitchd -debug -config-file "$dir/config.json" \
      -log-file "$log" -rules-path "$dir/rules" > "$out/daemon.out" 2>&1 &
    daemon=$!
    for _ in $(seq 1 80); do
        if nft list table inet opensnitch > /dev/null 2>&1; then break; fi
        sleep 0.25
    done
    for _ in $(seq 1 80); do
        if bpftool --json map list 2> /dev/null | jq --exit-status 'any(.[]; .name == "execMap")' > /dev/null 2>&1; then break; fi
        sleep 0.25
    done
    sleep 1
    if ! kill -0 "$daemon" 2>/dev/null; then
        say "the daemon died at its start; see $out/daemon.out and $log"
        return 2
    fi
    say "table: $(bpftool --json map list 2> /dev/null | jq --raw-output '[.[] | select(.name == "execMap") | "\(.type) max_entries=\(.max_entries)"] | first // "not held"')"
}

stop_daemon() {
    if [ -n "${daemon:-}" ]; then
        kill "$daemon" 2>/dev/null
        wait "$daemon" 2>/dev/null
        daemon=""
    fi
}

cleanup() {
    stop_daemon
    if [ -n "${listener:-}" ]; then
        kill "$listener" 2>/dev/null
        wait "$listener" 2>/dev/null
    fi
}
trap cleanup EXIT

wait_for_line() {
    local file=$1 pattern=$2 limit=${3:-900}
    for _ in $(seq 1 "$limit"); do
        if grep --quiet -- "$pattern" "$file" 2>/dev/null; then return 0; fi
        sleep 0.1
    done
    return 1
}

plain_log() { sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log"; }
log_lines() { wc --lines < "$log"; }

run_shape() {
    local mode=$1
    local gate
    if [ "$mode" = thread ]; then gate=/tmp/threadexit/gate-thread; else gate=/tmp/threadexit/gate-single; fi
    local pout=$out/probe-$mode.out
    local offsets=$out/offsets-$mode.txt
    mkdir -p /tmp/threadexit/gate-thread /tmp/threadexit/gate-single
    rm -f /tmp/threadexit/gate-thread/go-1 /tmp/threadexit/gate-thread/go-2 /tmp/threadexit/gate-thread/go-3 /tmp/threadexit/gate-thread/go-4
    rm -f /tmp/threadexit/gate-single/go-1 /tmp/threadexit/gate-single/go-2 /tmp/threadexit/gate-single/go-3 /tmp/threadexit/gate-single/go-4
    : > "$pout"
    : > "$offsets"
    say ""
    say "=== shape $mode, arm $arm"
    start_daemon || return 2
    "$probe" "$gate" "$port" "$mode" > "$pout" 2>&1 &
    local probe_pid=$!
    if ! wait_for_line "$pout" '^probe pid '; then
        say "the probe printed no pid line"; cat "$pout"; return 2
    fi
    local pid
    pid=$(awk '/^probe pid /{print $3; exit}' "$pout")
    say "probe pid $pid"
    # What: the table's entry for the process, asked until the insert is there.
    # Why: the entry is written at the start of the process's own execve, and
    # the reading that matters is whether it is still there after the thread.
    for _ in $(seq 1 100); do
        if python3 "$dir/table-key.py" present "$pid" > /dev/null 2>&1; then break; fi
        sleep 0.1
    done
    say "table before go-1: $(python3 "$dir/table-key.py" present "$pid")"
    bpftool --json map dump name execMap > "$out/table-$mode-before.json" 2>/dev/null
    printf 'before-go-1 %s\n' "$(log_lines)" >> "$offsets"

    touch "$gate/go-1"
    wait_for_line "$pout" '^connect-1 '
    sleep 1
    printf 'after-connect-1 %s\n' "$(log_lines)" >> "$offsets"
    say "connect-1 probe: $(grep -- '^connect-1 ' "$pout")"

    touch "$gate/go-2"
    wait_for_line "$pout" '^second-thread '
    sleep 1
    printf 'after-go-2 %s\n' "$(log_lines)" >> "$offsets"
    say "after-go-2 probe: $(grep -- '^second-thread ' "$pout")"
    say "table after the thread stage: $(python3 "$dir/table-key.py" present "$pid")"
    bpftool --json map dump name execMap > "$out/table-$mode-after-thread.json" 2>/dev/null

    touch "$gate/go-3"
    wait_for_line "$pout" '^connect-2 '
    sleep 1
    printf 'after-connect-2 %s\n' "$(log_lines)" >> "$offsets"
    say "connect-2 probe: $(grep -- '^connect-2 ' "$pout")"
    say "table after connect-2: $(python3 "$dir/table-key.py" present "$pid")"

    touch "$gate/go-4"
    wait "$probe_pid"
    local status=$?
    sleep 1
    printf 'after-process-end %s\n' "$(log_lines)" >> "$offsets"
    say "probe exit status: $status"
    say "table after the process ended: $(python3 "$dir/table-key.py" absent "$pid")"
    bpftool --json map dump name execMap > "$out/table-$mode-after-exit.json" 2>/dev/null
    plain_log > "$out/daemon-$mode.plain"
    stop_daemon
  }

run_shape thread
run_shape single
say ""
say "=== done arm $arm"
