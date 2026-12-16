#!/bin/bash
# install-probe.sh: builds the probe's programs and writes the two rules the
# probe is judged with.
#
# usage: install-probe.sh
#
# Reads the C sources from ../sources beside this script and writes everything
# else under $PROBE_DIR (default /root/osprobe), which must be writable by the
# account that runs the daemon, because the daemon reads the rules folder from
# there.
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
sources="$here/../sources"
# What: the files the reproduction repository holds, which this probe shares.
# Why: the two programs and the listener are one copy in the repository, kept
# with the reproduction they belong to, so this folder reaches them there.
shared="$here/../opensnitch-forked-child-judged-as-its-parent-reproduction"
dir=${PROBE_DIR:-/root/osprobe}

# What: one folder each for the built programs, the rules, the arm logs, the
# copied sources and the two helpers an arm starts.
# Why: an arm's log is the evidence for its counts, and a run of this probe
# overwrites nothing outside these folders.
mkdir -p "$dir/bin" "$dir/rules" "$dir/logs" "$dir/src" "$dir/scripts"

# What: copies the sources in beside the built programs.
# Why: the log of an arm then says which source built the program it ran.
cp --force "$shared/sources/parent.c" "$shared/sources/child.c" \
  "$sources/threadexec.c" "$sources/spawnexec.c" "$sources/spin.c" "$dir/src/"

# What: the listener an arm's child connects to, and the counter that reads the
# table.
# Why: run-arm.sh and leak.sh start them from $dir/scripts, so a run needs them
# beside the built programs and not in the checkout they came from.
cp --force "$shared/scripts/listener.py" "$here/table-count.py" "$dir/scripts/"

# What: the five probe programs.
# Why: parent forks and its child execs; child connects once; threadexec execs
# from a thread that is not the leader, which is the shape that leaves a table
# entry behind; spawnexec starts a program through posix_spawn, a class that
# must leave none; spin burns a processor and makes no system call.
gcc -O1 -o "$dir/bin/parent" "$dir/src/parent.c"
gcc -O1 -o "$dir/bin/child" "$dir/src/child.c"
gcc -O1 -pthread -o "$dir/bin/threadexec" "$dir/src/threadexec.c"
gcc -O1 -o "$dir/bin/spawnexec" "$dir/src/spawnexec.c"
gcc -O1 -o "$dir/bin/spin" "$dir/src/spin.c"
chmod 755 "$dir/bin/parent" "$dir/bin/child" "$dir/bin/threadexec" \
  "$dir/bin/spawnexec" "$dir/bin/spin"

# What: a reject rule on the program that forks the probe child.
# Why: a reject ends the connection at once (errno 103), where a deny only drops
# the packet and waits for a prompt, so an arm needs no one to answer a prompt.
cat > "$dir/rules/10-reject-parent.json" <<'JSON'
{
 "created": "2026-11-30T19:00:00-05:00",
 "updated": "2026-11-30T19:00:00-05:00",
 "name": "10-reject-parent",
 "description": "Refuses every connection judged as the program that forks the probe child.",
 "action": "reject",
 "duration": "always",
 "operator": {
  "type": "simple",
  "operand": "process.path",
  "data": "/root/osprobe/bin/parent",
  "sensitive": false,
  "list": []
 },
 "enabled": true,
 "precedence": false,
 "nolog": false
}
JSON

# What: an allow rule on the probe child.
# Why: it is the other half of the pair, so a connection judged rightly is
# allowed and needs no prompt either.
cat > "$dir/rules/20-allow-child.json" <<'JSON'
{
 "created": "2026-11-30T19:00:00-05:00",
 "updated": "2026-11-30T19:00:00-05:00",
 "name": "20-allow-child",
 "description": "Lets the probe child's own connection through.",
 "action": "allow",
 "duration": "always",
 "operator": {
  "type": "simple",
  "operand": "process.path",
  "data": "/root/osprobe/bin/child",
  "sensitive": false,
  "list": []
 },
 "enabled": true,
 "precedence": false,
 "nolog": false
}
JSON

ls -l "$dir/bin" "$dir/rules"
echo "=== probe built"
