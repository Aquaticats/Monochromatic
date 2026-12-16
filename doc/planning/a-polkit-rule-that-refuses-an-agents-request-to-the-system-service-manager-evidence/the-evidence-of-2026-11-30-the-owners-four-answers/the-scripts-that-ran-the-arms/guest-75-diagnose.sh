#!/bin/bash
# Places the four diagnostic rules instead of the page's rule and asks each of the four
# ids about a unit shaped like a Pi run's, so that an exit status names the answer the
# helper gave: reboot refuses on an empty answer, halt on "leave", suspend on "run",
# hibernate when the spawn threw.
set -u
R=/var/tmp/zp/results
log=$R/diagnose.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
{
  echo "===== DIAGNOSE at=$(date --iso-8601=seconds) helper=$(sha256sum /usr/local/libexec/an-agent-run-asked-polkit | cut -c1-8) helper-head=$(sed -n 4p /usr/local/libexec/an-agent-run-asked-polkit)"
  mv --no-target-directory /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules /var/tmp/zp/results/rule-removed-for-diagnose.rules 2>/dev/null
  install -m 0640 -o root -g polkitd /var/tmp/zp/zp-diagnose.rules /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  sleep 2
  hr systemd-run --user --unit=pi-zp-diag --slice=app.slice --collect --quiet -- sleep 120
  p=$(hr systemctl --user show --property=MainPID --value pi-zp-diag)
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  for action in reboot halt suspend hibernate; do
    t0=$(date +%s%N)
    pkcheck --action-id "org.freedesktop.login1.$action" --process "$p,$st,1000" >/dev/null 2>&1
    echo "diagnose action=$action exit=$? micros=$(( ($(date +%s%N) - t0) / 1000 ))"
  done
  hr systemctl --user stop pi-zp-diag >/dev/null 2>&1
  rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  mv --no-target-directory /var/tmp/zp/results/rule-removed-for-diagnose.rules /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules 2>/dev/null
  sleep 1
} >>"$log" 2>&1
tail -8 "$log"
