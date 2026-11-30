#!/bin/bash
# reproduce-on-a-clean-machine.sh: the draft issue's reproduction, end to end, on
# a machine that has nothing of this probe on it yet.
#
# usage: reproduce-on-a-clean-machine.sh <upstream-tree> <stock|patched> [patch]
#
#   upstream-tree  a checkout of evilsocket/opensnitch at the commit under test
#   stock          the kernel program as upstream wrote it
#   patched        the kernel program with the patch given as the third argument
#
# Exits 0 when the child's connection was made, which is the expected behaviour,
# and 1 when the daemon judged the child as the program that forked it and the
# reject rule ended the connection.
# So a red run is the fault reproduced.
#
# Run as root.  It writes /tmp/probe, which is the layout the draft names, starts
# a listener and one daemon, and removes both when it ends.
set -uo pipefail
tree=${1:?usage: reproduce-on-a-clean-machine.sh <upstream-tree> <stock|patched> [patch]}
kind=${2:?usage: reproduce-on-a-clean-machine.sh <upstream-tree> <stock|patched> [patch]}
patch=${3:-}
here=$(cd -- "$(dirname -- "$0")" && pwd)
dir=/tmp/probe
port=18080
log=$dir/osprobe-daemon.log

# What: the folders the draft's paths name.
# Why: the draft's rules and its programs are named /tmp/probe/parent and
# /tmp/probe/child, so a run of it uses those paths and no other.
mkdir -p "$dir/rules"

# What: the two rules the draft describes.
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
 "operator": {"type": "simple", "operand": "process.path", "data": "/tmp/probe/parent", "sensitive": false, "list": []},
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
 "operator": {"type": "simple", "operand": "process.path", "data": "/tmp/probe/child", "sensitive": false, "list": []},
 "enabled": true,
 "precedence": false,
 "nolog": false
}
JSON

# What: the forking program and the program the child becomes.
# Why: the draft names their paths and not their source, and the probe's own two
# programs are what makes the execve wide and the connection observable.
cp "$here/../sources/parent.c" "$here/../sources/child.c" "$dir/"
gcc -O1 -o "$dir/parent" "$dir/parent.c"
gcc -O1 -o "$dir/child" "$dir/child.c"

# What: the daemon's configuration, its own shipped file with one setting
# changed.
# Why: an arm starts a daemon, and the stock setting ends every connection that
# is open when one starts.
jq '.Internal.FlushConnsOnStart = false' /etc/opensnitchd/default-config.json > "$dir/config.json"

# What: the kernel program under test, built against the running kernel's
# headers, and the daemon from the same tree.
# Why: the table the draft fills is the kernel program's, and the daemon reads
# /proc/<pid>/exe for the events it sends.
bash "$here/kernel-program.sh" "$tree" "$kind" "$patch" > "$dir/build.log" 2>&1 || {
    echo "the kernel programs did not build; see $dir/build.log"
    tail -20 "$dir/build.log"
    exit 2
}
( cd "$tree/daemon" && go build -o opensnitchd . ) || {
    echo "the daemon did not build"
    exit 2
}
install -m755 "$tree/daemon/opensnitchd" /usr/local/bin/opensnitchd

# What: the listener the child connects to, and one daemon at debug level with
# no UI, so its DefaultAction allow decides whatever no rule matches.
# Why: without a listener the child's connect is refused, which would hide the
# difference the run is looking for.
python3 "$here/listener.py" "$port" > "$dir/listener.log" 2>&1 &
listener=$!
: > "$log"
/usr/local/bin/opensnitchd -debug -config-file "$dir/config.json" \
  -log-file "$log" -rules-path "$dir/rules" > "$dir/daemon.out" 2>&1 &
daemon=$!

cleanup() {
    kill "$daemon" 2>/dev/null
    kill "$listener" 2>/dev/null
    pkill --full "sleep 3600" 2>/dev/null
}
trap cleanup EXIT

for _ in $(seq 1 60); do
    if nft list table inet opensnitch > /dev/null 2>&1; then break; fi
    sleep 0.25
done
sleep 1
if ! kill -0 "$daemon" 2>/dev/null; then
    echo "the daemon died before the first try; see $dir/daemon.out"
    exit 2
fi

# What: the table filled, which is the draft's second step.
# Why: a full table is what makes the kernel program send an exec event before
# the new image is in place.
for _ in $(seq 1 1100); do /usr/bin/sleep 3600 & done
sleep 8
entries=$(bpftool --json map dump name execMap | jq 'length')
echo "the table holds $entries entries"
echo "the table is $(bpftool --json map list | jq --raw-output '.[] | select(.name == "execMap") | "\(.type) max_entries=\(.max_entries)"')"

# What: the draft's third step, once.
# Why: this is the try the run's exit status is taken from.
"$dir/parent" "$dir/child" 5800000 0 "$port" 2>&1 | tee "$dir/try-1.out"
first=$(grep --count 'connect failed: errno 103' "$dir/try-1.out")

echo "--- the daemon's own lines for that try"
sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" \
  | grep --extended-regexp 'eBPF exec event.*/tmp/probe/(parent|child) -> \[/tmp/probe/child|\(10-reject-parent\)|\(20-allow-child\)' \
  | tail -4

# What: the draft's fifth step, with the table emptied first.
# Why: the same probe on the same machine with an empty table is the other half
# of the pair, and its reading says whether the run could see an allowed
# connection at all.
pkill --full "sleep 3600"
sleep 4
echo "the table holds $(bpftool --json map dump name execMap | jq 'length') entries after the fillers ended"
: > "$log"
"$dir/parent" "$dir/child" 5800000 0 "$port" 2>&1 | tee "$dir/try-2.out"
second=$(grep --count 'connect failed: errno 103' "$dir/try-2.out")
echo "--- the daemon's own lines for that try"
sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$log" \
  | grep --extended-regexp 'eBPF exec event.*/tmp/probe/(parent|child) -> \[/tmp/probe/child|\(10-reject-parent\)|\(20-allow-child\)' \
  | tail -4

if [ "$first" -gt 0 ]; then
    echo "the fault is here: the child's connection was judged as the program that forked it"
    exit 1
fi
if [ "$second" -gt 0 ]; then
    echo "the full-table try was allowed and the empty-table try was not; that pair is not the draft's"
    exit 2
fi
echo "no fault: the child was judged as itself, with the table full and with it empty"
exit 0
