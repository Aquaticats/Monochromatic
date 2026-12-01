#!/bin/bash
# Runs one pkcheck of a listed id about a unit shaped like a Pi run's, timed, and says
# what the helper answered when it is run by hand. For the arms where the helper fails,
# the interesting number is how long polkit waits before it answers.
# usage: guest-70-one-check.sh <label>
set -u
R=/var/tmp/zp/results
label=${1:?}
log=$R/one-check.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
{
  echo "===== ONE CHECK $label at=$(date --iso-8601=seconds)"
  echo "helper: $(head -3 /usr/local/libexec/an-agent-run-asked-polkit 2>&1 | tail -1)"
  echo "helper by hand, pid 1: $(/usr/local/libexec/an-agent-run-asked-polkit 1 2>&1) exit=$?"
  hr systemd-run --user --unit="pi-zp-one-$label" --slice=app.slice --collect --quiet -- sleep 120
  p=$(hr systemctl --user show --property=MainPID --value "pi-zp-one-$label")
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  echo "subject pid=$p cgroup=$(awk -F: '$1 == "0" {print $3}' "/proc/$p/cgroup")"
  t0=$(date +%s%N)
  pkcheck --action-id org.freedesktop.login1.reboot --process "$p,$st,1000"
  echo "reboot exit=$? micros=$(( ($(date +%s%N) - t0) / 1000 ))"
  t0=$(date +%s%N)
  pkcheck --action-id org.freedesktop.systemd1.manage-units --process "$p,$st,1000"
  echo "manage-units exit=$? micros=$(( ($(date +%s%N) - t0) / 1000 ))"
  hr systemctl --user stop "pi-zp-one-$label" >/dev/null 2>&1
  journalctl -u polkit.service --since '-1 min' --no-pager --no-hostname -q 2>/dev/null | grep -i 'an-agent-run\|error' | tail -5
} >>"$log" 2>&1
tail -14 "$log"
