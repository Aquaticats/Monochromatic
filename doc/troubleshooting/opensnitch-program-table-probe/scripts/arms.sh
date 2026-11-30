#!/bin/bash
# arms.sh: runs the four arms that separate the fault from its absence, for one
# kernel program.
#
# usage: arms.sh <prefix> [tries]
#
#   prefix  the label each arm's log carries, for example v180-stock
#   tries   how many tries an arm runs; 20 by default
#
# The four arms:
#
#   <prefix>-room-spin0   the table empty, nothing else running
#   <prefix>-full-spin0   the table filled by 1100 sleeping programs
#   <prefix>-stale-spin0  the table filled by 1100 programs that exec from a
#                         thread and end, which is the shape that leaves an entry
#   <prefix>-full-spin4   the table filled, four programs sharing the two
#                         processors
#
# Every arm gives the child's execve a 5.8 MB environment and drops the child's
# own file from the page cache first, which is what widens the execve enough for
# the daemon to read /proc/<pid>/exe before the new image is in place.
set -uo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
prefix=${1:?usage: arms.sh <prefix> [tries]}
tries=${2:-20}
runner="$here/run-arm.sh"

timeout 900 bash "$runner" "$prefix-room-spin0"  "$tries" 5800000 0 0    0 sleep
timeout 900 bash "$runner" "$prefix-full-spin0"  "$tries" 5800000 0 1100 0 sleep
timeout 900 bash "$runner" "$prefix-stale-spin0" "$tries" 5800000 0 1100 0 threaded
timeout 1200 bash "$runner" "$prefix-full-spin4" "$tries" 5800000 0 1100 4 sleep
echo "=== arms finished for $prefix"
