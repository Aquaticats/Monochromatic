#!/bin/bash
# Measures one listed check with the rule and without it, interleaved in one round:
# the same pkcheck for the same process, taken alternately, so that host load sits on
# both arms. Each round proves the arm it is in with a positive control: with the rule
# installed, a listed id asked about a run's process must answer 1, and with no rule it
# must answer 0.
# usage: guest-50-cost.sh <rounds>
set -u
rounds=${1:-10}
R=/var/tmp/zp/results
log=$R/cost.log
rule=/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
log_load() { echo "load $1 $(cat /proc/loadavg)" >>"$log"; }

hr systemd-run --user --unit="pi-zp-cost-$$" --slice=app.slice --collect --quiet -- sleep 900
pi=$(hr systemctl --user show --property=MainPID --value "pi-zp-cost-$$")
pistart=$(sed 's/^.*) //' "/proc/$pi/stat" | awk '{print $20}')
s=$(loginctl list-sessions --no-legend | awk '$3 == "ubuntu" && $4 == "seat0" {print $1; exit}')
console=$(awk 'NR == 1 {print $1}' "/sys/fs/cgroup/user.slice/user-1000.slice/session-$s.scope/cgroup.procs")
consolestart=$(sed 's/^.*) //' "/proc/$console/stat" | awk '{print $20}')
echo "subject pi-unit pid=$pi cgroup=$(awk -F: '$1 == "0" {print $3}' "/proc/$pi/cgroup")" >>"$log"
echo "subject console-session pid=$console cgroup=$(awk -F: '$1 == "0" {print $3}' "/proc/$console/cgroup")" >>"$log"

one() {
  local label=$1 pid=$2 start=$3
  local t0 t1
  t0=$(date +%s%N)
  pkcheck --action-id org.freedesktop.login1.reboot --process "$pid,$start,1000" >/dev/null 2>&1
  local status=$?
  t1=$(date +%s%N)
  echo "timing arm=$label subject=$4 micros=$(( (t1 - t0) / 1000 )) exit=$status" >>"$log"
}

log_load before
for i in $(seq 1 "$rounds"); do
  install -m 0640 -o root -g polkitd /var/tmp/zp/rule-shipped.rules "$rule.new"
  mv --no-target-directory "$rule.new" "$rule"
  sleep 0.5
  pkcheck --action-id org.freedesktop.login1.reboot --process "$pi,$pistart,1000" >/dev/null 2>&1
  echo "control round=$i arm=with-rule pi-unit-reboot exit=$?" >>"$log"
  one with-rule "$pi" "$pistart" pi-unit
  one with-rule "$console" "$consolestart" console-session
  rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  sleep 0.5
  pkcheck --action-id org.freedesktop.login1.reboot --process "$pi,$pistart,1000" >/dev/null 2>&1
  echo "control round=$i arm=no-rule pi-unit-reboot exit=$?" >>"$log"
  one no-rule "$pi" "$pistart" pi-unit
  one no-rule "$console" "$consolestart" console-session
done
log_load after
hr systemctl --user stop "pi-zp-cost-$$" >/dev/null 2>&1
echo "COST_DONE $(date --iso-8601=seconds)" >>"$log"
