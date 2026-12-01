#!/bin/bash
# assert.sh: shows whether the daemon judges the forked child as itself, and
# asserts that it does.
#
# usage: assert.sh
#
# It runs after build.sh, on the listener and the daemon build.sh started, and
# after the control try build.sh made.  It makes the try with a full table
# several times and one try after it, and prints, for each one, the table's
# count and type, the child's own line, and the daemon's own lines for that try:
#
#   full-table-N       the table filled by sleeping programs, started in
#                      batches until the table is full; N counts the tries
#   empty-table-again  the same program again after those programs have ended
#
# Exits 0 when the child was judged as itself on every try, which is the
# expected behaviour.  Exits 1 when a try's connection was ended by the reject
# rule on the program that forked the child, which is the fault.  Exits 2 when
# the probe could not run at all, or when the table could not be filled, which
# are failures of the setup: a try made with room left in the table shows nothing.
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

table_room() {
    bpftool --json map list 2> /dev/null \
      | jq '[.[] | select(.name == "execMap") | .max_entries] | first // 0'
}

table_kind() {
    bpftool --json map list 2> /dev/null \
      | jq --raw-output '[.[] | select(.name == "execMap") | .type] | first // "not held"'
}

# What: how many lines of one kind the daemon wrote since a line of its log.
# Why: when the table does not fill, the reader needs to know whether the
# programs were started and seen at all, or were seen and then left.
daemon_count_since() {
    local from=$1 about=$2
    sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" \
      | tail -n "+$((from + 1))" \
      | grep --text --count --extended-regexp "$about"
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

# What: the table filled, which is the reproduction's second step: sleeping
# programs are started in small batches until the table is full.
# Why: a full table is what makes the kernel program send an exec event before
# the child's new image is in place.  How many programs that takes is asked of
# the machine and not assumed: on a hosted runner with four processors the
# kernel program recorded 207 of 1100 programs that were started at once, and
# the table held 235 of its 1024 entries.  So the step looks after every batch,
# and stops at a bound when the table will not fill.
room=$(table_room)
kind=$(table_kind)
fill_from=$(wc --lines < "$log")
fill_pids=()
# What: the most filling programs one run starts, and the longest it keeps trying.
# Why: at the share of programs that runner recorded, about a fifth, a table with
# room for 1024 needs about five times as many programs; six times the room
# leaves a margin, and each sleeping program costs the machine memory until the
# try is over.  The time bound is for a machine that starts them slowly.
fill_most=$((room * 6))
fill_until=$(( $(date +%s) + 240 ))
fill_seen='eBPF exec event.*/sleep -> \[/usr/bin/sleep 3600\]'

# What: whether the table is full.
# Why: the release's table refuses an insert when it holds as many entries as it
# has room for, so for it full is that count.  The patched table is a
# least-recently-used one, which evicts instead of refusing and may hold fewer
# entries than its room; for it, full is the kernel program having sent the
# daemon as many of the filling programs as the table has room for.
table_is_full() {
    local now
    if [ "$kind" = hash ]; then
        now=$(table_entries)
    else
        now=$(daemon_count_since "$fill_from" "$fill_seen")
    fi
    [ "${now:-0}" -ge "$room" ]
}

full=no
while [ "${#fill_pids[@]}" -lt "$fill_most" ] && [ "$(date +%s)" -lt "$fill_until" ]; do
    for _ in $(seq 1 25); do
        /usr/bin/sleep 3600 &
        fill_pids+=("$!")
    done
    sleep 0.25
    if table_is_full; then
        full=yes
        break
    fi
done

running=0
for fill_pid in "${fill_pids[@]}"; do
    if kill -0 "$fill_pid" 2> /dev/null; then running=$((running + 1)); fi
done
entries=$(table_entries)
printf '\n=== the table after %s sleeping programs were started: %s entries (%s); %s of them are running; the daemon logged an exec event for %s\n' \
  "${#fill_pids[@]}" "${entries:-0}" "$(table_shape)" "$running" "$(daemon_count_since "$fill_from" "$fill_seen")"
if [ "$full" != yes ] || [ "$running" -lt "$room" ]; then
    echo "the table is not full, so this run cannot show the fault either way, and counts nothing."
    echo "what this machine did with the sleeping programs:"
    printf '  exit events the daemon logged since they were started: %s\n' "$(daemon_count_since "$fill_from" 'eBPF exit event')"
    printf '  processors online: %s; processors possible: %s\n' "$(nproc)" "$(cat /sys/devices/system/cpu/possible 2> /dev/null)"
    printf '  the most processes this account may run: %s\n' "$(ulimit -u)"
    kill "${fill_pids[@]}" 2> /dev/null || true
    exit 2
fi

# What: a wait until the daemon's log has stood still for three seconds, bounded
# at two minutes.
# Why: the fault needs the daemon to act on the child's early exec event at once.
# The tries used to begin in the second the table became full, while the daemon
# still had the exec events of thousands of sleeping programs to work through; on
# a hosted runner it then printed an exec event for fewer than half of the tries.
# Whether waiting changes how often the fault shows is what the runs after this
# change measure: the README has their counts.
quiet_from=$(date +%s)
quiet_until=$((quiet_from + 120))
quiet_lines=$(wc --lines < "$log")
quiet_seconds=0
while [ "$(date +%s)" -lt "$quiet_until" ] && [ "$quiet_seconds" -lt 3 ]; do
    sleep 1
    quiet_now=$(wc --lines < "$log")
    if [ "$quiet_now" = "$quiet_lines" ]; then
        quiet_seconds=$((quiet_seconds + 1))
    else
        quiet_seconds=0
        quiet_lines=$quiet_now
    fi
done
printf '\n=== before the tries the step waited %s seconds for the daemon; its log then stood still for %s seconds at %s lines\n' \
  "$(( $(date +%s) - quiet_from ))" "$quiet_seconds" "$quiet_lines"

# What: the try with the table full, made several times over the same full table.
# Why: the fault is a race between the kernel program's early exec event and the
# kernel putting the child's new image in place, so one try can miss it.  On a
# hosted runner with four processors three of seven single tries showed it.  The
# tries of one run are not independent: the first run of ten showed it on three
# tries in a row and the second on none.  Both kernel programs get the same
# tries, and the count is printed for each.
full_tries=${FULL_TABLE_TRIES:-10}
full_misjudged=0
for full_try in $(seq 1 "$full_tries"); do
    if ! try "full-table-$full_try"; then
        full_misjudged=$((full_misjudged + 1))
    fi
done
printf '\n=== with the table full, %s of %s tries judged the child as something else\n' "$full_misjudged" "$full_tries"
kill "${fill_pids[@]}" 2> /dev/null || true
sleep 4
printf '\n=== the table after those programs ended: %s entries (%s)\n' "$(table_entries)" "$(table_shape)"

try empty-table-again

printf '\n=== result\n'
if [ "$full_misjudged" -gt 0 ]; then
    echo "the fault is here: with the table full, the daemon judged the child as the"
    echo "program that forked it on $full_misjudged of $full_tries tries, and the reject rule on that program ended those connections"
    exit 1
fi
if [ "$failed" -ne 0 ]; then
    echo "the child was judged as something else with the table empty and never with it full:"
    echo "that is not the fault this reproduction shows; read that try's own lines"
    exit 1
fi
echo "no fault: the child was judged as itself on all $full_tries tries with the table full, and with it empty"
exit 0
