#!/bin/bash
# 00-the-exit-tracepoint-this-machine-carries: keeps the running kernel's own
# description of the exit tracepoint.
#
# usage: 00-the-exit-tracepoint-this-machine-carries.sh
#
# The mended patch asks, on a kernel from 6.16 on, whether the exiting task was
# its thread group's last, by reading the field the tracepoint writes.  The
# kernel's own format file names that field and its place in the entry, so a
# reader of the measurement can check the patch's struct against the kernel that
# ran it instead of against this round's reading of the kernel's source.
set -uo pipefail
BASE=/root/threadtable
LOG=$BASE/logs
mkdir -p "$LOG"
{
    echo "=== the exit tracepoint, as the running kernel describes it, $(date --iso-8601=seconds)"
    echo "kernel $(uname -r)"
    for format in /sys/kernel/tracing/events/sched/sched_process_exit/format \
        /sys/kernel/debug/tracing/events/sched/sched_process_exit/format; do
        if [ -r "$format" ]; then
            echo "--- $format"
            cat "$format"
            exit 0
        fi
    done
    echo "no tracefs format file is readable on this machine"
    echo "--- what tracefs answers instead"
    ls /sys/kernel/tracing 2>&1 | head -5
    ls /sys/kernel/debug/tracing 2>&1 | head -5
    mount | grep --extended-regexp 'tracefs|debugfs'
} > "$LOG/00-exit-tracepoint-format.txt" 2>&1
cat "$LOG/00-exit-tracepoint-format.txt"
