#!/bin/bash
# reproduce-on-a-clean-machine.sh: one arm of the reproduction, end to end, on a
# machine that has nothing of it on it yet.
#
# usage: reproduce-on-a-clean-machine.sh <upstream-tree> <stock|patched> [patch]
#
#   upstream-tree  a checkout of evilsocket/opensnitch at the release under test
#   stock          the kernel program as that release ships it
#   patched        the kernel program with the patch given as the third argument
#
# It runs build.sh and then assert.sh, so one command makes one arm:
#
#   sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch stock
#   sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch patched \
#     "$PWD/patches/on-v1.8.0.patch"
#
# Exits 0 when the child's connection was made, which is the expected behaviour,
# and 1 when the daemon judged the child as the program that forked it and the
# reject rule ended the connection.  So a red run is the fault reproduced.
# Exits 2 when the arm could not be built or started.
#
# Run as root.  It writes /tmp/probe, installs what build.sh installs, starts a
# listener and one daemon, and stops both when it ends.  A workflow job runs
# build.sh and assert.sh as two steps, so that a failure of the setup and a
# failure of the expectation are two different red steps; this script is what a
# person runs by hand.
set -uo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
tree=${1:?usage: reproduce-on-a-clean-machine.sh <upstream-tree> <stock|patched> [patch]}
kind=${2:?usage: reproduce-on-a-clean-machine.sh <upstream-tree> <stock|patched> [patch]}
patch=${3:-}

if ! bash "$here/build.sh" "$tree" "$kind" "$patch"; then
    echo "the arm could not be built or started; that is a failure of the setup"
    exit 2
fi
bash "$here/assert.sh"
status=$?

if [ -r /tmp/probe/daemon.pid ]; then
    kill "$(cat /tmp/probe/daemon.pid)" 2> /dev/null || true
fi
if [ -r /tmp/probe/listener.pid ]; then
    kill "$(cat /tmp/probe/listener.pid)" 2> /dev/null || true
fi
exit "$status"
