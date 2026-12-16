#!/bin/sh
# What: the time one shadowed start adds over a real tool run, in two arms
# interleaved in one round: the arm that names the start, and the arm that falls
# back to the descriptor because the machine gives no folder of ours.
# Why: the naming route makes a folder, a link and a removal per start; a reader
# of the report must be able to see what that costs against the start it belongs to.
# Each round times the same 20 starts in each arm, alternating, and never mixes
# them across rounds.
set -u
root=/home/user/temp/agent/shadow-identity-a-program-a-shadow-starts-shows-its-tools-name-where-the-kernel-shows-a-processs-name-scratch/cost-arms
export HOME="$root/home-named"
export XDG_RUNTIME_DIR="$root/names"
export TMPDIR="$root/tmp-named"
unset DBUS_SESSION_BUS_ADDRESS
mkdir -p "$HOME" "$TMPDIR"
named_path="$root/shadow-named:$root/real:/usr/bin:/bin"
descriptor_path="$root/shadow-descriptor:$root/real:/usr/bin:/bin"
count=20
echo "kernel: $(uname -r)"
echo "starts per arm per round: $count"
round=1
while [ "$round" -le 5 ]; do
  start=$(date +%s%N)
  i=0
  while [ "$i" -lt "$count" ]; do
    PATH="$named_path" "$root/shadow-named/rg" needle "$root/holds-no-such-file"; i=$((i+1))
  done
  named_ns=$(($(date +%s%N) - start))
  start=$(date +%s%N)
  i=0
  while [ "$i" -lt "$count" ]; do
    HOME="$root/home-descriptor" XDG_RUNTIME_DIR="$root/unusable" TMPDIR="$root/unusable" PATH="$descriptor_path" "$root/shadow-descriptor/rg" needle "$root/holds-no-such-file"; i=$((i+1))
  done
  descriptor_ns=$(($(date +%s%N) - start))
  echo "round $round: named arm $named_ns ns for $count starts ($(($named_ns / count)) ns each); descriptor arm $descriptor_ns ns for $count starts ($(($descriptor_ns / count)) ns each)"
  round=$((round + 1))
done
start=$(date +%s%N)
i=0
while [ "$i" -lt 200 ]; do
  /usr/bin/true; i=$((i+1))
done
true_ns=$(($(date +%s%N) - start))
echo "control: 200 runs of /usr/bin/true alone: $true_ns ns ($(($true_ns / 200)) ns each)"
