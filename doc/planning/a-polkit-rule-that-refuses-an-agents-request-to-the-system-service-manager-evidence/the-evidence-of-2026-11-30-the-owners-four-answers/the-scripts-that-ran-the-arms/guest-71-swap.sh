#!/bin/bash
# Swaps the helper between the shipped text and the slow one, and asks the same check
# after each step, so that a rule that stops answering is told apart from a helper that
# answers wrongly.
set -u
R=/var/tmp/zp/results
log=$R/swap.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
ask() {
  local label=$1
  hr systemd-run --user --unit="pi-zp-swap-$label" --slice=app.slice --collect --quiet -- sleep 60
  local p st
  p=$(hr systemctl --user show --property=MainPID --value "pi-zp-swap-$label")
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  local t0
  t0=$(date +%s%N)
  pkcheck --action-id org.freedesktop.login1.reboot --process "$p,$st,1000" >/dev/null 2>&1
  echo "step=$label reboot exit=$? micros=$(( ($(date +%s%N) - t0) / 1000 )) helper=$(sha256sum /usr/local/libexec/an-agent-run-asked-polkit | cut -c1-8)" >>"$log"
  hr systemctl --user stop "pi-zp-swap-$label" >/dev/null 2>&1
}
{
  echo "===== SWAP at=$(date --iso-8601=seconds)"
  bash /var/tmp/zp/guest-10-install.sh shipped >/dev/null
  touch /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  sleep 2
  ask shipped
  bash /var/tmp/zp/guest-10-install.sh slow >/dev/null
  sleep 2
  ask slow
  touch /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  sleep 2
  ask slow-again
  bash /var/tmp/zp/guest-10-install.sh shipped-helper-again >/dev/null
  sleep 2
  ask shipped-again
  journalctl -u polkit.service --since '-2 min' --no-pager --no-hostname -q | tail -10
} >>"$log" 2>&1
tail -20 "$log"
