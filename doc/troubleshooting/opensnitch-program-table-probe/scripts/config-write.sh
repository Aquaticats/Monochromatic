#!/bin/bash
# config-write.sh: writes the daemon's configuration for a probe run.
#
# usage: config-write.sh
#
# Takes the daemon's own shipped configuration and changes one setting:
# Internal.FlushConnsOnStart becomes false, so that starting a daemon for an arm
# does not end a connection that is already open.  On the rented machine the
# connection that setting ended, measured once, was the SSH session running the
# arm.
set -euo pipefail
dir=${PROBE_DIR:-/root/osprobe}
mkdir -p "$dir/logs"

# What: the shipped configuration with one setting changed.
# Why: an arm starts its own daemon, and the stock setting ends open connections
# when one starts.
jq '.Internal.FlushConnsOnStart = false' /etc/opensnitchd/default-config.json > "$dir/config.json"

# What: the settings that decide what an arm is measuring.
# Why: they are printed into the log of the setup, so a reader can tell a stock
# value from a changed one.
jq '.Internal, .DefaultAction, .InterceptUnknown, .ProcMonitorMethod, .Ebpf' "$dir/config.json"
