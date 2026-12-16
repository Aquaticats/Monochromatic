#!/bin/bash
# Places the diagnostic rule, asks one listed check, and shows what polkitd logged.
set -u
R=/var/tmp/zp/results
log=$R/spawn-probe.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
{
  echo "===== SPAWN PROBE at=$(date --iso-8601=seconds) helper=$(sha256sum /usr/local/libexec/an-agent-run-asked-polkit | cut -c1-8)"
  install -m 0644 /var/tmp/zp/zp-spawn-probe.rules /etc/polkit-1/rules.d/50-zp-spawn-probe.rules
  sleep 2
  hr systemd-run --user --unit=pi-zp-spawn --slice=app.slice --collect --quiet -- sleep 60
  p=$(hr systemctl --user show --property=MainPID --value pi-zp-spawn)
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  pkcheck --action-id org.freedesktop.login1.reboot --process "$p,$st,1000" >/dev/null 2>&1
  echo "pkcheck exit=$?"
  sleep 1
  journalctl -u polkit.service --since '-1 min' --no-pager --no-hostname -q | grep -i "zp-spawn-probe\|an-agent-run\|Error" | tail -10
  rm -f /etc/polkit-1/rules.d/50-zp-spawn-probe.rules
  sleep 1
  hr systemctl --user stop pi-zp-spawn >/dev/null 2>&1
} >>"$log" 2>&1
tail -14 "$log"
