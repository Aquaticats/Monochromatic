#!/bin/bash
# Attaches the read-denying profile to the shipped helper, or takes it away, and says
# what the helper answers under it.
# usage: guest-65-helper-profile.sh <load|remove>
set -u
R=/var/tmp/zp/results
log=$R/helper-profile.log
case "${1:?}" in
  load)
    install -m 0644 /var/tmp/zp/za-helper-read-denied.profile /etc/apparmor.d/za-helper-read-denied
    apparmor_parser --skip-cache --replace /etc/apparmor.d/za-helper-read-denied 2>&1
    ;;
  remove)
    apparmor_parser --skip-cache --remove /etc/apparmor.d/za-helper-read-denied 2>&1
    rm -f /etc/apparmor.d/za-helper-read-denied
    ;;
esac
{
  echo "===== HELPER PROFILE $1 at=$(date --iso-8601=seconds)"
  echo "profiles named za-an-agent-run-asked-polkit: $(aa-status 2>/dev/null | grep -c za-an-agent-run)"
  echo "helper by hand as polkitd, pid 1: $(runuser -u polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1 2>&1) exit=$?"
  echo "helper by hand as polkitd, its own pid: $(runuser -u polkitd -- /usr/local/libexec/an-agent-run-asked-polkit $$ 2>&1) exit=$?"
  echo "confinement of a helper run by hand: $(aa-exec -p za-an-agent-run-asked-polkit -- cat /proc/self/attr/current 2>&1)"
  journalctl --sync 2>/dev/null
  echo "denials:"
  journalctl -k --since '-1 min' --no-pager 2>/dev/null | grep 'apparmor="DENIED"' | tail -5
} >>"$log" 2>&1
tail -20 "$log"
