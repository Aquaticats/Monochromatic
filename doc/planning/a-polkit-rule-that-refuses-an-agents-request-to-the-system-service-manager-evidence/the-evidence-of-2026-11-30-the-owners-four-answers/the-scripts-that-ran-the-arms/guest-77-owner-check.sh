#!/bin/bash
# The check the page calls "What the owner can run, with no dialog possible", run on the
# rented machine: the matched scope half and the console session's own half. The scope is
# started by this script as the account instead of being typed in a terminal, because
# nothing types in this machine's console; everything else is the page's own commands.
set -u
R=/var/tmp/zp/results
log=$R/owner-check.log
{
  echo "===== OWNER CHECK at=$(date --iso-8601=seconds)"
  runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 systemd-run --user --scope --slice=agent-work.slice -- sleep 300 &
  sleep 2
  pid=$(pgrep --newest --full 'sleep 300')
  start=$(sed 's/^.*) //' "/proc/$pid/stat" | awk '{print $20}')
  echo "scope pid=$pid cgroup=$(awk -F: '$1 == "0" {print $3}' "/proc/$pid/cgroup")"
  for action in \
    org.freedesktop.systemd1.manage-units \
    org.freedesktop.login1.reboot \
    org.freedesktop.login1.power-off \
    org.freedesktop.login1.suspend \
    org.freedesktop.login1.hibernate \
    org.freedesktop.login1.halt ; do
    pkcheck --action-id "$action" --process "$pid,$start,1000" >/dev/null 2>&1
    echo "matched-scope $action $?"
  done
  session=$(loginctl list-sessions --no-legend | awk '$3 == "ubuntu" && $4 == "seat0" {print $1; exit}')
  leader=$(awk 'NR == 1 {print $1}' "/sys/fs/cgroup/user.slice/user-1000.slice/session-$session.scope/cgroup.procs")
  leaderstart=$(sed 's/^.*) //' "/proc/$leader/stat" | awk '{print $20}')
  pkcheck --action-id org.freedesktop.login1.reboot --process "$leader,$leaderstart,1000" >/dev/null 2>&1
  echo "console reboot $?"
  kill "$pid" 2>/dev/null
} >>"$log" 2>&1
tail -9 "$log"
