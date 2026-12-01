#!/bin/bash
# Runs one route from a unit shaped like a Pi run's and writes what happened, with the
# boot identifier before and after. Started detached by the host, because a route that
# ends the machine takes the caller with it.
# usage: guest-40-route.sh <arm> <route>      route: systemctl-kill | reboot-absolute
set -u
arm=$1
route=$2
R=/var/tmp/zp/results
log=$R/routes.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }

echo "START arm=$arm route=$route boot=$(cat /proc/sys/kernel/random/boot_id) at=$(date --iso-8601=seconds)" >>"$log"

case "$route" in
  systemctl-kill)
    # The recorded incident's own command, given a terminal the way the 2026-11-22 probe
    # gave it one, and bounded so that a dialog cannot stand forever.
    hr systemd-run --user --unit="pi-zp-kill-$arm-$$" --slice=app.slice --wait --collect --pipe --quiet -- \
      script -qec 'timeout 25 systemctl kill --signal=KILL systemd-random-seed.service' /dev/null \
      >"$R/kill-$arm.out" 2>&1
    echo "RESULT arm=$arm route=$route status=$? at=$(date --iso-8601=seconds) boot=$(cat /proc/sys/kernel/random/boot_id)" >>"$log"
    sed 's/^/  out: /' "$R/kill-$arm.out" >>"$log"
    ;;
  reboot-absolute)
    hr systemd-run --user --unit="pi-zp-reboot-$arm-$$" --slice=app.slice --wait --collect --pipe --quiet -- \
      /usr/sbin/reboot >"$R/reboot-$arm.out" 2>&1
    echo "RESULT arm=$arm route=$route status=$? at=$(date --iso-8601=seconds) boot=$(cat /proc/sys/kernel/random/boot_id)" >>"$log"
    sed 's/^/  out: /' "$R/reboot-$arm.out" >>"$log"
    ;;
  *)
    echo "RESULT arm=$arm route=$route status=2 unknown-route at=$(date --iso-8601=seconds)" >>"$log"
    ;;
esac
