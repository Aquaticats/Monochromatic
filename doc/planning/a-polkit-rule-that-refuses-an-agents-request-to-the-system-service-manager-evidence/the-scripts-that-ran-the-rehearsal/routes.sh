#!/bin/bash
# Host-side: one power route per round, from inside the run-shaped unit, with the
# guest's boot id read before and after to tell "the request was refused" from
# "the machine went down".
set -u
HERE=/home/user/temp/agent/planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session-scratch/keep
arm=$1; shift
while [ $# -gt 0 ]; do
  route=$1; shift
  boot_before=$("$HERE/za.sh" boot 2>/dev/null | head -1)
  echo "== $arm $route start boot=$boot_before at=$(date --iso-8601=seconds)"
  case "$route" in
    desktop-*) "$HERE/za.sh" session-route "$arm" "$route" >/dev/null 2>&1 || true ;;
    second-account-own-tree) "$HERE/za.sh" second-tree reboot >/dev/null 2>&1 || true ;;
    *) "$HERE/za.sh" route "$arm" "$route" >/dev/null 2>&1 || true ;;
  esac
  sleep 25
  if ! "$HERE/za.sh" boot >/dev/null 2>&1; then
    echo "   the guest stopped answering; waiting for ssh"
    "$HERE/za.sh" wait-ssh >/dev/null 2>&1 || { echo "   ssh did not come back"; exit 1; }
    sleep 10
  fi
  boot_after=$("$HERE/za.sh" boot 2>/dev/null | head -1)
  if [ "$boot_before" != "$boot_after" ]; then
    echo "   TOOK EFFECT: the boot id changed, $boot_after"
  else
    echo "   refused or no effect: the boot id is still $boot_after"
  fi
  "$HERE/za.sh" sh 'sudo -n tail -4 /var/tmp/za/results/routes.log' 2>/dev/null | tail -4
done
