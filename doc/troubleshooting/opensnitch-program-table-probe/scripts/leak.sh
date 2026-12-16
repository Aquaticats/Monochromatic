#!/bin/bash
# leak.sh: measures which kind of program leaves an entry in the daemon's table
# of programs after the program has ended.
#
# usage: leak.sh
#
# One daemon runs for the whole measurement.  Each class of program is run one
# process at a time, each process is waited for, and the table is counted before
# and after the class, so a class that leaves nothing behind shows the same count
# on both sides.
set -uo pipefail
dir=${PROBE_DIR:-/root/osprobe}
log="$dir/logs/leak.log"
: > "$log"
: > "$dir/logs/leak-summary.txt"
daemon=""
cleanup() {
    if [ -n "$daemon" ]; then kill "$daemon" 2>/dev/null; wait "$daemon" 2>/dev/null; fi
}
trap cleanup EXIT

/usr/local/bin/opensnitchd -debug -config-file "$dir/config.json" \
  -log-file "$log" -rules-path "$dir/rules" > /dev/null 2>&1 &
daemon=$!
for _ in $(seq 1 60); do
    if nft list table inet opensnitch > /dev/null 2>&1; then break; fi
    sleep 0.25
done
sleep 1
if ! kill -0 "$daemon" 2>/dev/null; then
    echo "the daemon died"
    tail -20 "$log"
    exit 1
fi

run_class() {
    name=$1
    count=$2
    python3 "$dir/scripts/table-count.py" > "$dir/logs/leak-before-$name.txt" 2>&1
    case $name in
    true)
        for _ in $(seq 1 "$count"); do /bin/true; done
        ;;
    threaded)
        for _ in $(seq 1 "$count"); do "$dir/bin/threadexec" /bin/true; done
        ;;
    spawn)
        for _ in $(seq 1 "$count"); do "$dir/bin/spawnexec" /bin/true; done
        ;;
    python)
        for _ in $(seq 1 "$count"); do python3 -c 'import subprocess; subprocess.run(["/bin/true"])'; done
        ;;
    shellpath)
        for _ in $(seq 1 "$count"); do env PATH=/nope1:/nope2:/nope3:/usr/bin /bin/sh -c '/bin/true'; done
        ;;
    esac
    sleep 1
    python3 "$dir/scripts/table-count.py" > "$dir/logs/leak-after-$name.txt" 2>&1
    before=$(head -1 "$dir/logs/leak-before-$name.txt")
    after=$(head -1 "$dir/logs/leak-after-$name.txt")
    echo "class $name count $count"
    echo "  before: $before"
    echo "  after:  $after"
    echo "class $name count $count | before: $before | after: $after" >> "$dir/logs/leak-summary.txt"
}

run_class true 100
run_class threaded 100
run_class spawn 100
run_class python 20
run_class shellpath 100
echo "=== leak classes finished"
