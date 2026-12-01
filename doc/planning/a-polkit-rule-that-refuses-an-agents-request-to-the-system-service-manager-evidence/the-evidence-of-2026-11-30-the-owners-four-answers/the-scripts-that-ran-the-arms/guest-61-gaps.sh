#!/bin/bash
# Prints what a profile in complain mode was asked for and had no rule for, one line
# per distinct path and mask, as the list to add.
# usage: guest-61-gaps.sh <minutes>
set -u
minutes=${1:-5}
log=/var/tmp/zp/results/apparmor-gaps.log
{
  echo "===== GAPS since ${minutes}min at=$(date --iso-8601=seconds)"
  journalctl -k --since "-${minutes} min" --no-pager --no-hostname 2>/dev/null |
    grep 'apparmor="ALLOWED"' |
    sed -E 's/.*operation="([a-z_]*)".*profile="([^"]*)".*name="([^"]*)".*requested_mask="([^"]*)".*/\2 \1 mask=\4 \3/' |
    sort | uniq -c | sort -rn
} >>"$log" 2>&1
tail -60 "$log"
