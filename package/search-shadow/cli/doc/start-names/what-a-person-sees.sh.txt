#!/bin/sh
# What: what a person reads about a search that goes through the shadow, on this
# machine's kernel: the process name, its command line, the file it runs, and
# whether `pgrep` by the tool's name finds it.
# Why: finding M1 is about exactly these four readings, and this is the run a
# reader of the report can repeat in a folder of their own.
# Every folder this writes is made by this script and none is removed, so no
# deletion path is computed here.
set -u
folder=/home/user/temp/agent/shadow-identity-a-program-a-shadow-starts-shows-its-tools-name-where-the-kernel-shows-a-processs-name-scratch/probe-6779
export HOME="$folder/home"
export XDG_RUNTIME_DIR="$folder/start-names"
unset DBUS_SESSION_BUS_ADDRESS
mkfifo "$folder/in"
export PATH="$folder/shadow:$folder/real:/usr/bin:/bin"
echo "kernel: $(uname -r)"
exec 3<>"$folder/in"
"$folder/shadow/grep" needle <&3 > /dev/null &
pid=$!
sleep 0.7
echo "process: $pid"
echo "comm: $(cat /proc/$pid/comm)"
echo "cmdline: $(tr '\0' ' ' < /proc/$pid/cmdline)"
echo "exe: $(readlink /proc/$pid/exe)"
echo "pgrep --exact grep found: $(pgrep --exact --count grep) process(es)"
echo "pgrep --full --exact 'grep needle' found: $(pgrep --full --exact --count 'grep needle') process(es)"
echo "folders left under the start names root: $(ls -1 "$folder/start-names/monochromatic-shadow-start-names-$(id -u)" | wc -l)"
kill "$pid"
wait "$pid" 2>/dev/null
echo "removed the search by its own process number"
