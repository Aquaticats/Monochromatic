#!/bin/sh
# Prints its verdict first and only then outlives polkit's own bound. It shows whether
# polkit reads a helper's output before the helper has ended.
printf '%s\n' run
printf '%s\n' "started pid=$$ at=$(date +%s%N)" >> /run/zp-helper/early.log
sleep 20
printf '%s\n' "ended pid=$$ at=$(date +%s%N)" >> /run/zp-helper/early.log
exit 0
