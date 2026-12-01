#!/bin/sh
# A helper that records when polkit started it, outlives polkit's own ten-second bound,
# and records when it ends. It says whether polkit started it and whether polkit killed it.
printf '%s\n' "started pid=$$ at=$(date +%s%N)" >> /run/zp-helper/slow.log
sleep 20
printf '%s\n' "ended pid=$$ at=$(date +%s%N)" >> /run/zp-helper/slow.log
printf '%s\n' leave
exit 0
