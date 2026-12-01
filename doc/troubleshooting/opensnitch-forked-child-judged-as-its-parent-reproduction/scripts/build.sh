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
    started_at=$(date +%s.%N)
}

# What: the seconds since this arm last started its daemon, to a hundredth.
# Why: a rule that queues is seen some time after a start, and how long that was
# is what tells a rule the daemon adds at once from one it adds later.
since_the_start() {
    awk --assign=from="$started_at" --assign=to="$(date +%s.%N)" 'BEGIN { printf "%.2f", to - from }'
}
start_daemon

# What: whether the daemon this arm started is still running.
daemon_alive() {
    kill -0 "$(cat "$dir/daemon.pid")" 2> /dev/null
}

# What: whether the daemon has made the rules that queue a connection for a
# verdict, and is still there to answer them.
# Why: a connect judged before those rules exist is not queued at all, so the arm
# waits for them and then checks the daemon is still there.  The two are asked
# together because a rule that queues with no daemon behind it lets every
# connection through unanswered: measured on 2026-12-01, a daemon that died at
# its start left its three queue rules in the kernel while they were watched for
# 24 s.  The tables they go in are the line's own: `v1.8.0` and `master` queue in
# a table whose name the daemon's own system firewall configuration gives, and
# `v1.7.2` queues in the `mangle` and `filter` tables that configuration names.
# So the tables are read from the configuration in the tree under test, and the
# arm waits for one of them to hold a rule that queues.
fw_tables=$(jq --raw-output '[.. | objects | .Table? // empty] | unique | .[]' \
  "$data/system-fw.json")
# What: whether one table holds a rule that queues, asked of its whole listing.
# Why: this script runs under `pipefail`.  Until 2026-12-01 the listing was piped
# into a search that stops at its first match, and a search that ends before the
# lister has written its last line leaves the lister on a broken pipe: the
# pipeline's status is then the lister's, and a rule that is there reads as
# absent.  That is what stopped this step on hosted runners: in five hosted runs
# of 2026-12-01 the old form, asked beside this one, said that no rule queued on
# 88 of 160 askings of the table `inet opensnitch`, each with the lister's status
# 141, while this form saw the rule at its second try in every one of the ten
# jobs.  So the listing is taken whole here, and `ask_in_the_old_form` below keeps
# asking the old way beside it, so that every run shows how often that form would
# have misread.
table_queues() {
    local listing
    listing=$(nft list table inet "$1" 2> /dev/null) || return 1
    grep --quiet 'queue' <<< "$listing"
}
queued() {
    local table
    daemon_alive || return 1
    for table in $fw_tables; do
        if table_queues "$table"; then
            return 0
        fi
    done
    return 1
}

# What: waits for a rule that queues, and says at which try it was seen and how
# long after the daemon's start that was.
# Why: a rule seen at the first try was added by the start itself, and one seen
# near the last was added by something later; the two call for different mends.
wait_until_queued() {
    local tries=$1 try
    for try in $(seq 1 "$tries"); do
        if queued; then
            echo "a rule that queues was seen at try $try of $tries, $(since_the_start) s after the daemon was started"
            return 0
        fi
        daemon_alive || return 1
        sleep 0.25
    done
    if queued; then
        echo "a rule that queues was seen after the last of $tries tries, $(since_the_start) s after the daemon was started"
        return 0
    fi
    echo "no rule that queues was seen in $tries tries, $(since_the_start) s after the daemon was started"
    return 1
}

# What: the question in the form this step asked it until 2026-12-01, asked twenty
# times of every table the configuration names that exists, with what the lister
# and the search each answered whenever the whole said no.
# Why: it showed on hosted runners that the old form misread a rule that was
# there, and it keeps showing how often.  A lister ended by a broken pipe answers
# 141.
ask_in_the_old_form() {
    local table yes no statuses
    for table in $fw_tables; do
        nft list table inet "$table" > /dev/null 2>&1 || continue
        yes=0; no=0; statuses=""
        for _ in $(seq 1 20); do
            if nft list table inet "$table" 2> /dev/null | grep --quiet 'queue'; then
                yes=$((yes + 1))
            else
                statuses="$statuses [${PIPESTATUS[*]}]"
                no=$((no + 1))
            fi
        done
        echo "--- the old form of the question, asked 20 times of the table inet $table, $(since_the_start) s after the daemon was started: $yes said a rule queues, $no said none; the lister's and the search's answers when it said none:${statuses:- none to show}"
    done
}

# What: the log the daemon writes once it has read this arm's configuration.
# Why: the arm's configuration names a log of its own, and the release's own file
# sets `Server.LogFile` to /var/log/opensnitchd.log, so the daemon moves to that
# file as soon as it has read the configuration and `-log-file` keeps only the
# lines it wrote before.  Measured on 2026-12-01 on a rented machine: of one
# start's whole log, `-log-file` held the first five lines and every line about
# the firewall was in /var/log/opensnitchd.log.
daemon_log_named_by_config() {
    local named
    named=$(jq --raw-output '.Server.LogFile // ""' "$dir/config.json" 2> /dev/null || true)
    if [ -n "$named" ] && [ -r "$named" ]; then printf '%s\n' "$named"; fi
}

# What: every line of both logs the daemon writes to, with its colour codes off.
# Why: the arm's configuration names a log of its own, and the release's own file
# sets `Server.LogFile` to /var/log/opensnitchd.log, so the daemon moves to that
# file while it reads the configuration and `-log-file` keeps only the lines
# before that point and the lines after it writes its configuration again.
# Measured on 2026-12-01 on a rented machine: of one start's whole log, `-log-file`
# held the first five lines and every line about the firewall, the process monitor
# and the kernel programs was in /var/log/opensnitchd.log.
both_logs() {
    local named
    named=$(daemon_log_named_by_config)
    sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" ${named:+"$named"} \
        "$dir/daemon.out" 2> /dev/null || true
}

# What: every line the daemon wrote about its firewall.
# Why: the words of a failed wait cannot say whether the daemon made an empty
# table, made no table at all, or lost the rules it had, and a hosted run keeps
# its log for 90 days: these lines are where that answer survives.
firewall_lines() {
    both_logs \
      | grep --text --extended-regexp \
          'firewall|nftables|interception|queue|configuration from disk|already running' \
      | grep --invert-match --extended-regexp '\[eBPF (exec|exit) event\]' \
      | tail --lines=40 \
      || echo "(neither log holds such a line)"
}

# What: what this step found, printed before it stops.
# Why: the step's own words are the only part of a hosted run's log that survives
# for the next round, so the whole ruleset and the daemon's own lines about its
# firewall are part of them.
report_no_queue_rule() {
    echo "$1"
    echo "--- the tables this machine holds:"
    nft list tables 2>&1 || true
    echo "--- the whole ruleset, as nft prints it:"
    nft list ruleset 2>&1 || true
    echo "--- the tables its own configuration names are: $fw_tables"
    ask_in_the_old_form
    echo "--- what the daemon wrote about its firewall:"
    firewall_lines
}

# What: stops the daemon this arm started, and waits for the table it made to go.
# Why: a daemon asked to stop deletes its rules and its table on the way out, and
# holds the netfilter queue for up to five seconds after that.  Measured on one
# rented machine on 2026-12-01: of ten stops, one ended at once, three in 1 s, one
# in 5 s and five in 6 s.  A start made in that window dies with `Error creating
# queue #0` and leaves its queue rules in the kernel with no daemon behind them,
# and a deletion the old daemon makes after the new one added its rules strips
# them; the step that left both was measured the same day, so the start that
# follows waits for the old daemon to end.  A table that outlives its daemon is
# deleted only when it is the one this step knows the daemon made for itself,
# `inet opensnitch`: the tables of the older line are `mangle`, `filter` and
# `nat`, names another nftables setup may own, and that line's rules go into the
# tables the machine already has by design, so a table left behind is not a
# hazard for it as it is for the newer ones.
stop_daemon() {
    local pid table held
    pid=$(cat "$dir/daemon.pid" 2> /dev/null || true)
    [ -n "$pid" ] || return 0
    kill "$pid" 2> /dev/null || true
    for _ in $(seq 1 80); do
        kill -0 "$pid" 2> /dev/null || break
        sleep 0.25
    done
    if kill -0 "$pid" 2> /dev/null; then
        echo "the daemon $pid was still running 20 s after SIGTERM; killing it"
        kill -9 "$pid" 2> /dev/null || true
        sleep 1
    fi
    for _ in $(seq 1 80); do
        held=no
        for table in $fw_tables; do
            if nft list table inet "$table" > /dev/null 2>&1; then held=yes; fi
        done
        if [ "$held" = no ]; then return 0; fi
        sleep 0.25
    done
    if nft list table inet opensnitch > /dev/null 2>&1; then
        echo "the table inet opensnitch outlived the daemon that made it; deleting it"
        nft delete table inet opensnitch 2> /dev/null || true
    fi
}

# What: the start of the daemon tried once more when the first one put no queue
# rules in place.
# Why: the daemon of `master` at a1353848 (`opensnitchd -version` 1.9.0) was seen
# to make its table and then no rule that queues, and to stay that way, while the
# start made right after it put both in place within a second: measured on one
# rented machine on 2026-12-01, twice, and never with `v1.7.2` or `v1.8.0`.  That
# reading was taken with the piped form of the question, which misreads a rule
# that is there (see `table_queues`), so it does not show that the daemon had made
# no rule; no hosted job has needed the second start since the listing is taken
# whole.  A start is the arm's setup, not something it measures, so the arm starts the
# daemon once more, and the two waits are 15 s each.  What the step found is
# printed before either wait's failure ends the arm, because a start that did not
# queue is the only thing a reader of a red hosted run needs to see.
if ! wait_until_queued 60; then
    report_no_queue_rule "the daemon put no rule that queues in place; starting it once more"
    stop_daemon
    start_daemon
    if ! wait_until_queued 60; then
        report_no_queue_rule "the daemon made no firewall rule that queues a connection for a verdict;"
        echo "see $dir/daemon.out, $log and the log its own configuration names"
        exit 2
    fi
fi
ask_in_the_old_form
sleep 1
if ! daemon_alive; then
    report_no_queue_rule "the daemon died before the first try; the rules it left are in the ruleset below"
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
    echo "programs, and every warning and error, from both of its logs:"
    # What: the matching lines are taken whole, and then cut to their first sixty.
    # Why: under `pipefail` a cut that ends before the search has written its last
    # line ends the search on a broken pipe, and the words for "no such line" were
    # then printed under sixty lines that were there.
    matching=$(both_logs \
      | grep --text --extended-regexp 'module|trying to load|eBPF events|ERR|WAR|IMP|rror' \
      || true)
    if [ -n "$matching" ]; then
        head --lines=60 <<< "$matching"
    else
        echo "(neither log holds such a line)"
    fi
    exit 2
fi
printf 'the kernel holds the table: %s\n' "$(bpftool --json map list 2> /dev/null \
  | jq --raw-output '[.[] | select(.name == "execMap")
      | .type + " max_entries=" + (.max_entries | tostring)] | first')"
# What: the objects the daemon says it loaded, for the reader of the run.
# Why: two arms are comparable only if each run names the objects it ran; a
# daemon that has not written the lines yet is not a failure of the setup.
both_logs | grep --text 'module loaded:' \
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
