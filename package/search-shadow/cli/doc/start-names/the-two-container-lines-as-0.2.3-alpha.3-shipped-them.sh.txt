#!/bin/sh
# What: the two container-check lines as 0.2.3-alpha.3 shipped them, run against a
# program started the way that release started one: through `/proc/self/fd/<n>`.
# Why: those lines look a process up by its exact kernel name; on this kernel a
# descriptor start gives the process the descriptor's number, so they find nothing
# and the check never ends. The same binary, started through a link named after the
# tool, is found, which is the green arm. Every container starts empty, so the
# working folder needs no removal first.
set -u
work=/tmp/old-lines
mkdir -p "$work"
cp /usr/bin/sleep "$work/grep"
cp /usr/bin/sleep "$work/find"
echo "kernel: $(uname -r)"
echo "--- red: started through the descriptor, the way 0.2.3-alpha.3 starts a compiled program"
sh -c 'exec 3<"$1"; exec /proc/self/fd/3 30' sh "$work/grep" &
sleep 0.5
echo "comm: $(cat /proc/$!/comm)"
echo "pgrep --newest --exact grep found: $(pgrep --newest --exact grep | wc --lines) process(es)"
kill %1 2>/dev/null
echo "--- green: started through a link whose own name is the tool's name"
mkdir -p "$work/names"
ln -s /proc/self/fd/3 "$work/names/grep"
sh -c 'exec 3<"$1"; exec "$2/names/grep" 30' sh "$work/grep" "$work" &
sleep 0.5
echo "comm: $(cat /proc/$!/comm)"
echo "pgrep --newest --exact grep found: $(pgrep --newest --exact grep | wc --lines) process(es)"
kill %2 2>/dev/null
wait 2>/dev/null
