#!/bin/bash
# assert.sh: shows whether the daemon judges the forked child as itself, and
# asserts that it does.
#
# usage: assert.sh
#
# It runs after build.sh, on the listener and the daemon build.sh started, and
# after the control try build.sh made.  It makes two tries and prints, for each
# one, the table's count and type, the child's own line, and the daemon's own
# lines for that try:
#
#   full-table     the table filled by 1100 sleeping programs
#   empty-table    the same program again after those 1100 have ended
#
# Exits 0 when the child was judged as itself on every try, which is the
# expected behaviour.  Exits 1 when a try's connection was ended by the reject
# rule on the program that forked the child, which is the fault.  Exits 2 when
# the probe could not run at all, which is a failure of the setup.
#
# Run as root.
set -uo pipefail
# What: the folders a root shell's PATH does not have when sudo keeps the
# caller's own.
# Why: nft and bpftool live in /usr/sbin, and this script is started the same way
# the building one is.
export PATH="$PATH:/usr/local/sbin:/usr/sbin:/sbin"
dir=/tmp/probe
port=18080
log=$dir/osprobe-daemon.log
failed=0

table_shape() {
    bpftool --json map list 2> /dev/null \
      | jq --raw-output '[.[] | select(.name == "execMap")
          | .type + " max_entries=" + (.max_entries | tostring)] | first // "not held"'
}

table_entries() {
    bpftool --json map dump name execMap 2> /dev/null | jq 'length'
}

# What: everything the daemon wrote about one try, with its colour codes off.
# Why: the daemon colours its lines, and the lines that name the stored path and
# the verdict are the ones a reader checks the child's own line against.
daemon_lines_since() {
    local from=$1
    local about='eBPF exec event.*/tmp/probe/(parent|child) -> \['
    about="$about|\(10-reject-parent\)|\(20-allow-child\)"
    sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" \
      | tail -n "+$((from + 1))" \
      | grep --extended-regexp "$about" \
      || echo "(the daemon wrote no line about this try)"
}

try() {
    local label=$1
    local before after status
    printf '\n=== try: %s\n' "$label"
    printf 'the table holds %s entries (%s)\n' "$(table_entries)" "$(table_shape)"
    before=$(wc --lines < "$log")
    "$dir/parent" "$dir/child" 5800000 0 "$port" > "$dir/try-$label.out" 2>&1
    status=$?
    cat "$dir/try-$label.out"
    sleep 1
    after=$(wc --lines < "$log")
    printf -- '--- the daemon on this try, from line %s of %s:\n' "$((before + 1))" "$log"
    daemon_lines_since "$before"
    if [ "$status" -eq 0 ] && grep --quiet 'connect ok' "$dir/try-$label.out"; then
        printf -- '--- judged as itself: the connection was made\n'
        return 0
    fi
    printf -- '--- judged as something else: the connection was not made\n'
    failed=1
    return 1
}

if [ ! -r "$log" ]; then
    echo "no daemon log at $log; run build.sh first"
    exit 2
fi
if ! kill -0 "$(cat "$dir/daemon.pid")" 2> /dev/null; then
    echo "the daemon is not running; see $dir/daemon.out"
    exit 2
fi

# What: the table filled, which is the reproduction's second step.
# Why: a full table is what makes the kernel program send an exec event before
# the child's new image is in place.
fill_pids=()
for _ in $(seq 1 1100); do
    /usr/bin/sleep 3600 &
    fill_pids+=("$!")
done
sleep 8
printf '\n=== the table after 1100 programs were started: %s entries (%s)\n' "$(table_entries)" "$(table_shape)"

try full-table
kill "${fill_pids[@]}" 2> /dev/null || true
sleep 4
printf '\n=== the table after those programs ended: %s entries (%s)\n' "$(table_entries)" "$(table_shape)"

try empty-table-again

printf '\n=== result\n'
if [ "$failed" -ne 0 ]; then
    echo "the fault is here: with the table full, the daemon judged the child as the"
    echo "program that forked it and the reject rule on that program ended the connection"
    exit 1
fi
echo "no fault: the child was judged as itself with the table full and with it empty"
exit 0
