#!/bin/bash
# Counts how many times polkit runs the helper for one check, for a run's process and for
# the console session's own, with a helper that records each run in /run.
set -u
R=/var/tmp/zp/results
log=$R/spawn-count.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
{
  echo "===== SPAWN COUNT at=$(date --iso-8601=seconds)"
  bash /var/tmp/zp/guest-10-install.sh counting >/dev/null
  sleep 1
  hr systemd-run --user --unit=pi-zp-count --slice=app.slice --collect --quiet -- sleep 120
  p=$(hr systemctl --user show --property=MainPID --value pi-zp-count)
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  s=$(loginctl list-sessions --no-legend | awk '$3 == "ubuntu" && $4 == "seat0" {print $1; exit}')
  c=$(awk 'NR == 1 {print $1}' "/sys/fs/cgroup/user.slice/user-1000.slice/session-$s.scope/cgroup.procs")
  cs=$(sed 's/^.*) //' "/proc/$c/stat" | awk '{print $20}')
  for pair in "run-shaped-unit:$p:$st" "console-session:$c:$cs"; do
    label=${pair%%:*}
    rest=${pair#*:}
    pid=${rest%%:*}
    start=${rest#*:}
    : >/run/zp-helper/calls.log
    pkcheck --action-id org.freedesktop.login1.reboot --process "$pid,$start,1000" >/dev/null 2>&1
    echo "check=$label exit=$? helper-runs=$(wc --lines </run/zp-helper/calls.log)"
  done
  : >/run/zp-helper/calls.log
  pkcheck --action-id org.freedesktop.systemd1.manage-units --process "$p,$st,1000" >/dev/null 2>&1
  echo "check=run-shaped-unit-manage-units exit=$? helper-runs=$(wc --lines </run/zp-helper/calls.log)"
  : >/run/zp-helper/calls.log
  pkcheck --action-id org.freedesktop.login1.inhibit-block-sleep --process "$p,$st,1000" >/dev/null 2>&1
  echo "check=run-shaped-unit-unlisted-id exit=$? helper-runs=$(wc --lines </run/zp-helper/calls.log)"
  hr systemctl --user stop pi-zp-count >/dev/null 2>&1
  bash /var/tmp/zp/guest-10-install.sh shipped-helper-again >/dev/null
} >>"$log" 2>&1
tail -10 "$log"
