#!/bin/bash
# 03-the-public-reproduction.sh: one arm of the public reproduction's own steps.
#
# usage: 03-the-public-reproduction.sh <stock|old-patch|mended>
#
#   stock      the kernel program as the release ships it
#   old-patch  the release's file with the reproduction's own patch
#   mended     the release's file with this folder's mended patch
#
# The steps are the public folder's own scripts, unchanged and copied here byte
# for byte: scripts/build.sh, then scripts/assert.sh.  They build and install the
# daemon of the release under test, fill the kernel's table with sleeping
# programs, and make the try with the table full as many times as assert.sh
# makes it (ten, and one more after the sleeping programs have ended).
#
# The arm's whole output is kept under /root/threadtable/out/public-<arm>/, and
# the daemon's own log is copied out of /tmp/probe with its colour codes off.
set -uo pipefail
BASE=/root/threadtable
CURRENT=$BASE/current
HERE=$CURRENT/scripts/run-on-the-rented-machine/from-the-public-reproduction
LOG=$BASE/logs
OUT=$BASE/out/public-$1
arm=${1:?usage: 03-the-public-reproduction.sh <stock|old-patch|mended>}
mkdir -p "$LOG" "$OUT"
exec > >(tee "$OUT/output.txt") 2>&1
echo "=== 03-the-public-reproduction, arm $arm, $(date --iso-8601=seconds)"

tree=$BASE/work/public-$arm
if [ ! -d "$tree" ]; then
    cp -a "$BASE/refs/v1.8.0" "$tree"
fi
( cd "$tree" && git restore -- ebpf_prog/opensnitch-procs.c )
echo "--- the file under test, before the arm's patch"
sha256sum "$tree/ebpf_prog/opensnitch-procs.c"

case "$arm" in
    stock)
        kind=stock
        patch=""
        ;;
    old-patch)
        kind=patched
        patch=$CURRENT/patches/the-patch-as-it-stands/on-v1.8.0.patch
        ;;
    mended)
        kind=patched
        patch=$CURRENT/patches/on-v1.8.0.patch
        ;;
    *)
        echo "03-the-public-reproduction: no such arm $arm" >&2
        exit 2
        ;;
esac
echo "--- arm kind $kind, patch ${patch:-none}"
if [ -n "$patch" ]; then
    sha256sum "$patch"
fi

# What: the setup step, which every arm must pass.
# Why: a run whose setup is red is a machine that could not build the daemon or
# the kernel programs, and that is not a reproduction of anything.
bash "$HERE/scripts/build.sh" "$tree" "$kind" "$patch"
setup_status=$?
echo "=== build.sh status $setup_status"
if [ "$setup_status" -ne 0 ]; then
    echo "=== the setup step failed; this arm counts nothing"
    cp /tmp/probe/osprobe-daemon.log "$OUT/daemon.log" 2>/dev/null || true
    exit 2
fi
sha256sum /usr/lib/opensnitchd/ebpf/opensnitch-procs.o "$tree/ebpf_prog/opensnitch-procs.c" \
    | tee "$OUT/object.txt"

# What: the asserting step, which counts the tries and says whether the child was
# judged as itself.
bash "$HERE/scripts/assert.sh"
assert_status=$?
echo "=== assert.sh status $assert_status"

cp /tmp/probe/osprobe-daemon.log "$OUT/daemon.log" 2>/dev/null || true
sed --regexp-extended 's/\x1b\[[0-9;]*m//g' "$OUT/daemon.log" > "$OUT/daemon.plain" 2>/dev/null || true
for label in full-table-1 full-table-2 full-table-3 full-table-4 full-table-5 full-table-6 \
    full-table-7 full-table-8 full-table-9 full-table-10 empty-table-again; do
    if [ -r "/tmp/probe/try-$label.out" ]; then
        cp "/tmp/probe/try-$label.out" "$OUT/try-$label.out"
    fi
done
if [ -r /tmp/probe/daemon.pid ]; then
    kill "$(cat /tmp/probe/daemon.pid)" 2> /dev/null || true
fi
if [ -r /tmp/probe/listener.pid ]; then
    kill "$(cat /tmp/probe/listener.pid)" 2> /dev/null || true
fi
sleep 1
echo "=== arm $arm: build.sh $setup_status, assert.sh $assert_status"
exit "$assert_status"
