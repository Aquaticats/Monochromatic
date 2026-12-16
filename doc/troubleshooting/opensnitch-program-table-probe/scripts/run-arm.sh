#!/bin/bash
# run-arm.sh: runs one arm of the probe.
#
# usage: run-arm.sh <label> <tries> <env-bytes> <failed-tries> <fillers> <spinners> [fill-kind]
#
#   label        the name this arm's log files carry
#   tries        how many times the probe runs (one control try is added first)
#   env-bytes    size of the environment the child's execve is given
#   failed-tries how many execve calls of a missing path come before the real one
#   fillers      how many programs fill the table before the tries
#   spinners     how many spin programs share the processors
#   fill-kind    sleep: each filling program stays alive, so every entry belongs
#                to a live process; threaded: each filling program execs from a
#                thread that is not its leader and then ends, which is the shape
#                that leaves an entry behind
#
# Starts one listener and one daemon of its own, keeps a positive control, and
# writes the arm's log, the plain copy of it, its per-try output, and one line
# appended to arms-summary.txt.
set -uo pipefail
label=$1
tries=$2
env_bytes=$3
failed=$4
fillers=$5
spinners=$6
fill_kind=${7:-sleep}
dir=${PROBE_DIR:-/root/osprobe}
log="$dir/logs/$label.log"
out="$dir/logs/$label.tries"
plain="$dir/logs/$label.plain"
: > "$log"
: > "$out"

filler_pids=()
spinner_pids=()
daemon=""
listener=""

cleanup() {
    for p in ${spinner_pids[@]+"${spinner_pids[@]}"}; do kill "$p" 2>/dev/null; done
    for p in ${filler_pids[@]+"${filler_pids[@]}"}; do kill "$p" 2>/dev/null; done
    if [ -n "$daemon" ]; then kill "$daemon" 2>/dev/null; wait "$daemon" 2>/dev/null; fi
    if [ -n "$listener" ]; then kill "$listener" 2>/dev/null; wait "$listener" 2>/dev/null; fi
}
trap cleanup EXIT

# What: the listener the child connects to.
# Why: without one the connect fails with ECONNREFUSED, which would hide the
# difference between a connection judged wrongly and one judged rightly.
python3 "$dir/scripts/listener.py" 18080 >> "$out" 2>&1 &
listener=$!
sleep 1

# What: this arm's own daemon, at debug level, with the probe's rules.
# Why: each arm starts with an empty table, and the debug level is what prints
# the exec event and the verdict a count is taken from.
/usr/local/bin/opensnitchd -debug -config-file "$dir/config.json" \
  -log-file "$log" -rules-path "$dir/rules" >> "$out" 2>&1 &
daemon=$!
for _ in $(seq 1 60); do
    if nft list table inet opensnitch > /dev/null 2>&1; then break; fi
    sleep 0.25
done
sleep 1
if ! kill -0 "$daemon" 2>/dev/null; then
    echo "arm $label: the daemon died before the first try"
    tail -20 "$log" "$out"
    exit 1
fi

# What: one try before anything is filled.
# Why: a count of connections judged as the parent means something only if the
# probe could see an allowed connection at all.
"$dir/bin/parent" "$dir/bin/child" 0 0 18080 >> "$out" 2>&1
control=$?

if [ "$fillers" -gt 0 ]; then
    for _ in $(seq 1 "$fillers"); do
        if [ "$fill_kind" = threaded ]; then
            "$dir/bin/threadexec" /bin/true &
            filler_pids+=("$!")
        else
            /usr/bin/sleep 3600 &
            filler_pids+=("$!")
        fi
    done
    sleep 3
fi

# What: the table's own shape at the moment the tries begin.
# Why: an arm's count is read beside how full the table was and which table it
# was, and the type and size are the kernel program's.
shape=$(bpftool --json map list 2> /dev/null | jq --raw-output '[.[] | select(.name == "execMap") | "\(.type) max_entries=\(.max_entries)"] | first // "not held"')
entries=$(bpftool --json map dump name execMap 2> /dev/null | jq 'length')

if [ "$spinners" -gt 0 ]; then
    for _ in $(seq 1 "$spinners"); do
        "$dir/bin/spin" &
        spinner_pids+=("$!")
    done
    sleep 1
fi

i=0
while [ "$i" -lt "$tries" ]; do
    "$dir/bin/parent" "$dir/bin/child" "$env_bytes" "$failed" 18080 >> "$out" 2>&1
    i=$((i + 1))
done

allowed=$(grep --count 'connect ok' "$out")
failures=$(grep --count 'connect failed: errno ' "$out")
aborted=$(grep --count 'connect failed: errno 103' "$out")
refused=$(grep --count 'connect failed: errno 111' "$out")
other=$((failures - aborted - refused))

# What: the daemon's log with its colour codes taken off.
# Why: the daemon colours its lines, and a count over the coloured text would
# miss a verdict.
sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" > "$plain"
to_parent=$(grep --count '10-reject-parent' "$plain")
to_child=$(grep --count '20-allow-child' "$plain")

summary="arm $label table=\"$shape\" fill=$fill_kind control=$control entries_before_tries=$entries tries=$tries allowed=$allowed aborted103=$aborted refused111=$refused other=$other judged_as_parent=$to_parent judged_as_child=$to_child"
echo "$summary"
echo "$summary" >> "$dir/logs/arms-summary.txt"
