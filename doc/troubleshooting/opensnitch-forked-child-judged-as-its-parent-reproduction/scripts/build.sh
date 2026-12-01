#!/bin/bash
# build.sh: builds everything one arm of the reproduction needs, puts it where
# the daemon reads it, and starts the two programs the arm talks to.
#
# usage: build.sh <upstream-tree> <stock|patched> [patch]
#
#   upstream-tree  a checkout of evilsocket/opensnitch at the release under test
#   stock          the kernel program as that release ships it
#   patched        the kernel program with the patch given as the third argument
#
# It writes everything it makes under /tmp/probe, and it installs three things
# where a package would: the three kernel programs under
# /usr/lib/opensnitchd/ebpf/, the daemon at /usr/local/bin/opensnitchd, and the
# daemon's own configuration under /etc/opensnitchd/.
#
# It leaves one listener and one daemon running in the background, for the
# asserting step.  reproduce-on-a-clean-machine.sh stops them when the arm ends;
# a workflow's job does not need to, because the job ends with its runner.
#
# Run as root.  Exits 2 when something this arm needs could not be built or
# started, which is a failure of the setup and not of the daemon under test.
set -euo pipefail
# What: the folders a root shell's PATH does not have when sudo keeps the
# caller's own.
# Why: nft and bpftool live in /usr/sbin, which a runner's PATH leaves out, and
# this script runs under a sudo that preserves its caller's PATH so that the
# tools go installed into the caller's account are found.
export PATH="$PATH:/usr/local/sbin:/usr/sbin:/sbin"
tree=${1:?usage: build.sh <upstream-tree> <stock|patched> [patch]}
kind=${2:?usage: build.sh <upstream-tree> <stock|patched> [patch]}
patch=${3:-}
here=$(cd -- "$(dirname -- "$0")" && pwd)
dir=/tmp/probe
port=18080
log=$dir/osprobe-daemon.log

# What: the folders the steps name.
# Why: the two rules and the two probe programs are named /tmp/probe/parent and
# /tmp/probe/child, so a run uses those paths and no other.
mkdir -p "$dir/rules"

# What: the two rules the reproduction describes.
# Why: a reject ends the socket at once, where a deny waits for a prompt nobody
# answers, so the run needs nobody at the keyboard.
cat > "$dir/rules/10-reject-parent.json" <<'JSON'
{
 "created": "2026-11-30T19:00:00-05:00",
 "updated": "2026-11-30T19:00:00-05:00",
 "name": "10-reject-parent",
 "description": "Refuses every connection judged as /tmp/probe/parent.",
 "action": "reject",
 "duration": "always",
 "operator": {
  "type": "simple",
  "operand": "process.path",
  "data": "/tmp/probe/parent",
  "sensitive": false,
  "list": []
 },
 "enabled": true,
 "precedence": false,
 "nolog": false
}
JSON
cat > "$dir/rules/20-allow-child.json" <<'JSON'
{
 "created": "2026-11-30T19:00:00-05:00",
 "updated": "2026-11-30T19:00:00-05:00",
 "name": "20-allow-child",
 "description": "Lets /tmp/probe/child's connection through.",
 "action": "allow",
 "duration": "always",
 "operator": {
  "type": "simple",
  "operand": "process.path",
  "data": "/tmp/probe/child",
  "sensitive": false,
  "list": []
 },
 "enabled": true,
 "precedence": false,
 "nolog": false
}
JSON

# What: the forking program and the program the child becomes.
# Why: the steps name their paths and not their source, and these two programs
# are what makes the execve wide and the connection observable.
cp --force "$here/../sources/parent.c" "$here/../sources/child.c" "$dir/"
gcc -O1 -o "$dir/parent" "$dir/parent.c"
gcc -O1 -o "$dir/child" "$dir/child.c"

# What: where this line keeps the daemon's own configuration files.
# Why: v1.8.0 and master keep them under daemon/data/, and v1.7.2 keeps them
# directly under daemon/.  A run is told the line it builds by its checkout
# alone, so the place is found by looking in the tree, in that order, and a
# line that has them in neither place stops the arm below instead of being
# measured with an empty configuration.
data=$tree/daemon/data
if [ ! -r "$data/default-config.json" ]; then
    data=$tree/daemon
fi

# What: the daemon's own configuration, where an install would put it.
# Why: the daemon ships this file, and the arm's own copy is made from it, so a
# machine that has never had the daemon installed still has the file the next
# step reads.  A missing file stops the arm here, rather than leaving an empty
# configuration to be measured.
install -D -m644 "$data/default-config.json" /etc/opensnitchd/default-config.json
install -D -m644 "$data/network_aliases.json" /etc/opensnitchd/network_aliases.json

# What: the daemon's configuration for this arm: its own file with one setting
# changed.
# Why: the stock setting ends every connection that is open when a daemon
# starts, and this arm starts one.
jq '.Internal.FlushConnsOnStart = false' /etc/opensnitchd/default-config.json > "$dir/config.json"

# What: the kernel program under test, built against the running kernel's
# headers, and put where the daemon loads it from.
# Why: the table the reproduction fills is the kernel program's table.
if ! bash "$here/kernel-program.sh" "$tree" "$kind" "$patch" > "$dir/build.log" 2>&1; then
    echo "the kernel programs did not build; the last lines of $dir/build.log:"
    tail --lines=20 "$dir/build.log"
    exit 2
fi

# What: the daemon's messages of the protocol it speaks to a UI.
# Why: the daemon does not build without them, and this release does not ship
# them generated.
if ! ( cd "$tree/proto" && make ../daemon/ui/protocol/ui.pb.go ); then
    echo "the protocol messages did not build"
    exit 2
fi

# What: the daemon from the same tree as the kernel programs.
# Why: the daemon turns an exec event into a process, and the pair under test is
# one release's daemon and one release's kernel program.
if ! ( cd "$tree/daemon" && go build -o opensnitchd . ); then
    echo "the daemon did not build"
    exit 2
fi
install -m755 "$tree/daemon/opensnitchd" /usr/local/bin/opensnitchd
/usr/local/bin/opensnitchd -version

# What: the listener the child connects to, and one daemon at debug level with
# no UI, so its own DefaultAction allow decides whatever no rule matches.
# Why: without a listener the child's connect is refused, which would hide the
# difference the reproduction is looking for.  Both are started with nohup, so
# that they outlive the shell this step runs in: the asserting step is another
# shell, and a process of this one would end with it.
: > "$log"
nohup python3 "$here/listener.py" "$port" > "$dir/listener.log" 2>&1 < /dev/null &
echo "$!" > "$dir/listener.pid"

# What: starts the daemon this arm measures.
# Why: it is started once, and once more below when the first start does not put
# its queue rules in place, so the start is written down in one place.
start_daemon() {
    nohup /usr/local/bin/opensnitchd -debug -config-file "$dir/config.json" \
      -log-file "$log" -rules-path "$dir/rules" > "$dir/daemon.out" 2>&1 < /dev/null &
    echo "$!" > "$dir/daemon.pid"
}
start_daemon

# What: whether the daemon has made the rules that queue a connection for a
# verdict.
# Why: a connect judged before those rules exist is not queued at all, so the arm
# waits for them and then checks the daemon is still there.  The tables they go
# in are the line's own: `v1.8.0` and `master` queue in a table whose name the
# daemon's own system firewall configuration gives, and `v1.7.2` queues in the
# `mangle` and `filter` tables that configuration names, adding its rules to
# tables the machine already has.  So the tables are read from the configuration
# in the tree under test, and the arm waits for one of them to hold a rule that
# queues.
fw_tables=$(jq --raw-output '[.. | objects | .Table? // empty] | unique | .[]' \
  "$data/system-fw.json")
queued() {
    local table
    for table in $fw_tables; do
        if nft list table inet "$table" 2> /dev/null | grep --quiet 'queue'; then
            return 0
        fi
    done
    return 1
}
wait_until_queued() {
    local tries=$1
    for _ in $(seq 1 "$tries"); do
        if queued; then return 0; fi
        sleep 0.25
    done
    queued
}

# What: the start of the daemon tried once more when the first one put no queue
# rules in place.
# Why: the daemon of `master` at a1353848 (`opensnitchd -version` 1.9.0) was seen
# to make its table and then no rule that queues, and to stay that way, while the
# start made right after it put both in place within a second: measured on one
# rented machine on 2026-12-01, twice, and never with `v1.7.2` or `v1.8.0`.  A
# start is the arm's setup, not something it measures, so the arm starts the
# daemon once more, and the two waits are 15 s each.
if ! wait_until_queued 60; then
    echo "the daemon put no rule that queues in place; starting it once more"
    echo "the tables its own configuration names are: $fw_tables"
    kill "$(cat "$dir/daemon.pid")" 2> /dev/null || true
    sleep 2
    start_daemon
    if ! wait_until_queued 60; then
        echo "the daemon made no firewall rule that queues a connection for a verdict;"
        echo "the tables its own configuration names are: $fw_tables"
        echo "see $dir/daemon.out and $log"
        tail --lines=20 "$dir/daemon.out" "$log"
        exit 2
    fi
fi
sleep 1
if ! kill -0 "$(cat "$dir/daemon.pid")" 2>/dev/null; then
    echo "the daemon died before the first try; see $dir/daemon.out and $log"
    tail --lines=20 "$dir/daemon.out" "$log"
    exit 2
fi

# What: the table of programs, asked of the kernel, with a bounded wait.
# Why: the table the reproduction fills belongs to the kernel program the daemon
# loads at its start, and the kernel is the one that knows whether it is there.
# The daemon's log is not asked: on a hosted runner the line that names the
# loaded object was not in the log when this step looked for it, while the same
# log already held the exec events only that object sends.
table_held() {
    bpftool --json map list 2> /dev/null \
      | jq --exit-status 'any(.[]; .name == "execMap")' > /dev/null 2>&1
}
for _ in $(seq 1 120); do
    if table_held; then break; fi
    sleep 0.25
done
if ! table_held; then
    echo "the kernel holds no table named execMap, so the daemon did not load the"
    echo "kernel program that holds it; what the daemon wrote about its kernel"
    echo "programs, and every warning and error, from $log and $dir/daemon.out:"
    sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" "$dir/daemon.out" \
      | grep --text --extended-regexp 'module|trying to load|eBPF events|ERR|WAR|IMP|rror' \
      | head --lines=60 \
      || echo "(neither file holds such a line)"
    exit 2
fi
printf 'the kernel holds the table: %s\n' "$(bpftool --json map list 2> /dev/null \
  | jq --raw-output '[.[] | select(.name == "execMap")
      | .type + " max_entries=" + (.max_entries | tostring)] | first')"
# What: the objects the daemon says it loaded, for the reader of the run.
# Why: two arms are comparable only if each run names the objects it ran; a
# daemon that has not written the lines yet is not a failure of the setup.
sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" "$dir/daemon.out" \
  | grep --text 'module loaded:' \
  || echo "(the daemon has written no 'module loaded' line yet)"

# What: one try before anything fills the table.
# Why: the asserting step's counts mean something only if this machine can let a
# connection through at all, so the try that shows that is part of the setup and
# fails here, where a reader reads it as the machine and not as the fault.
lines_before=$(wc --lines < "$log")
"$dir/parent" "$dir/child" 5800000 0 "$port" > "$dir/try-control-with-an-empty-table.out" 2>&1
control=$?
cat "$dir/try-control-with-an-empty-table.out"
sleep 1
printf -- '--- the daemon on the control try, from line %s of %s:\n' "$((lines_before + 1))" "$log"
sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" \
  | tail -n "+$((lines_before + 1))" \
  | grep --extended-regexp 'eBPF exec event|\(10-reject-parent\)|\(20-allow-child\)' \
  || echo "(the daemon wrote no line about the control try)"
if [ "$control" -ne 0 ]; then
    echo "the control try was not allowed on a machine with a nearly empty table,"
    echo "so this machine cannot show an allowed connection and the arm counts nothing"
    exit 2
fi
echo "=== one listener on 127.0.0.1:$port and one daemon, both running, and the control try was allowed"
