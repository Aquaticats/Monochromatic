#!/bin/bash
# Asks the same check after each way of making polkitd re-read its rules, with a helper
# that outlives its bound, so that a rule that stops answering is told apart from one
# polkitd never recompiles.
set -u
R=/var/tmp/zp/results
log=$R/reload.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
ask() {
  hr systemd-run --user --unit="pi-zp-rl-$1" --slice=app.slice --collect --quiet -- sleep 60
  local p st
  p=$(hr systemctl --user show --property=MainPID --value "pi-zp-rl-$1")
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  pkcheck --action-id org.freedesktop.login1.reboot --process "$p,$st,1000" >/dev/null 2>&1
  echo "step=$1 reboot exit=$? rule=$(md5sum /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules | cut -c1-8) helper=$(sha256sum /usr/local/libexec/an-agent-run-asked-polkit | cut -c1-8)" >>"$log"
  hr systemctl --user stop "pi-zp-rl-$1" >/dev/null 2>&1
}
{
  echo "===== RELOAD at=$(date --iso-8601=seconds)"
  bash /var/tmp/zp/guest-10-install.sh shipped >/dev/null
  sleep 2
  ask A-rule-installed-shipped-helper
  bash /var/tmp/zp/guest-10-install.sh slow >/dev/null
  sleep 2
  ask B-slow-helper
  touch /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  sleep 2
  ask C-after-touch
  printf '%s\n' '// a line appended' >>/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
  sleep 2
  ask D-after-append
  cp /var/tmp/zp/rule-shipped.rules /etc/polkit-1/rules.d/zz-copy.rules
  chown root:polkitd /etc/polkit-1/rules.d/zz-copy.rules
  chmod 0640 /etc/polkit-1/rules.d/zz-copy.rules
  sleep 2
  ask E-second-rule-file
  rm -f /etc/polkit-1/rules.d/zz-copy.rules
  systemctl restart polkit.service
  sleep 2
  ask F-after-restart
  bash /var/tmp/zp/guest-10-install.sh shipped-helper-again >/dev/null
  sleep 2
  ask G-shipped-helper
} >>"$log" 2>&1
tail -12 "$log"
