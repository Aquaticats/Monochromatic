#!/bin/bash
# 02-one-arm-of-the-shapes.sh: runs one arm's four shapes.
#
# usage: 02-one-arm-of-the-shapes.sh <arm>
#
#   arm  one of the objects 01-prepare.sh built: master-stock,
#        master-old-patch, master-mended, and the same three at v1.8.0
#
# It installs that arm's kernel program, starts the listener and, for each of the
# four shapes, a daemon of its own, and keeps every reading under
# /root/threadtable/out/<arm>/<shape>/.
set -uo pipefail
BASE=/root/threadtable
LOG=$BASE/logs
arm=${1:?usage: 02-one-arm-of-the-shapes.sh <arm>}
mkdir -p "$LOG"
exec > >(tee -a "$LOG/02-shapes-$arm.txt") 2>&1
echo "=== 02-one-arm-of-the-shapes, arm $arm, $(date --iso-8601=seconds)"
python3 "$BASE/current/scripts/run-on-the-rented-machine/run-one-arm.py" "$arm"
status=$?
echo "=== arm $arm finished with status $status"
exit "$status"
