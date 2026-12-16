#!/bin/bash
# Puts a hand-written AppArmor profile on the guest's polkitd, with and without the two
# lines the page places in /etc/apparmor.d/local/polkitd, and says what each state does.
# The guest ships no profile of its own for polkitd, so this profile is written for the
# rehearsal and stands in for this distribution's /etc/apparmor.d/polkitd.
# usage: guest-60-apparmor.sh load <complain|enforce> <grant|no-grant>
#        guest-60-apparmor.sh remove
set -u
R=/var/tmp/zp/results
log=$R/apparmor.log
action=${1:?}

case "$action" in
  load)
    flags=${2:?complain or enforce}
    grant=${3:?grant or no-grant}
    install -m 0644 /var/tmp/zp/polkitd.profile /etc/apparmor.d/polkitd
    if [ "$grant" = grant ]; then
      install -m 0644 /var/tmp/zp/apparmor-local-polkitd-ubuntu /etc/apparmor.d/local/polkitd
    else
      printf '%s\n' "# no grant for the helper in this arm" >/etc/apparmor.d/local/polkitd
    fi
    apparmor_parser --skip-cache --replace --write-cache /etc/apparmor.d/polkitd 2>&1
    if [ "$flags" = complain ]; then
      aa-complain /etc/apparmor.d/polkitd 2>&1
    else
      aa-enforce /etc/apparmor.d/polkitd 2>&1
    fi
    systemctl reset-failed polkit.service 2>/dev/null
    systemctl restart polkit.service
    sleep 2
    ;;
  remove)
    aa-remove-unknown 2>&1
    rm -f /etc/apparmor.d/local/polkitd
    rm -f /etc/apparmor.d/polkitd
    apparmor_parser --skip-cache --remove /etc/apparmor.d/polkitd 2>&1
    systemctl reset-failed polkit.service 2>/dev/null
    systemctl restart polkit.service
    sleep 2
    ;;
  *)
    echo "usage: guest-60-apparmor.sh load <complain|enforce> <grant|no-grant> | remove"
    exit 2
    ;;
esac

{
  echo "===== APPARMOR action=$action ${2:-} ${3:-} at=$(date --iso-8601=seconds)"
  echo "polkitd pid: $(systemctl show --property=MainPID --value polkit.service)"
  pid=$(systemctl show --property=MainPID --value polkit.service)
  echo "polkitd confinement: $(cat "/proc/$pid/attr/current" 2>&1)"
  echo "profile in the kernel set: $(aa-status 2>/dev/null | grep -c polkitd)"
  echo "local file: $(cat /etc/apparmor.d/local/polkitd 2>&1 | tr '\n' '|')"
  echo "helper by hand as polkitd: $(runuser -u polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1 2>&1)"
  echo "polkitd alive: $(systemctl is-active polkit.service)"
  echo "recent denials:"
  journalctl --sync 2>/dev/null
  journalctl -k --since '-2 min' --no-pager 2>/dev/null | grep 'apparmor="DENIED"' | tail -20
  echo "recent polkitd errors:"
  journalctl -u polkit.service --since '-2 min' --no-pager 2>/dev/null | tail -20
} >>"$log" 2>&1
tail -40 "$log"
