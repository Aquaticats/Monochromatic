#!/bin/bash
# Starts the unit shaped like a run's, in the account's own user manager:
# user@1000.service/app.slice/<unit>.service, started by --unit exactly as the
# driver starts a run.
# usage: guest-30-start-unit.sh <unit> probe <label> [masked]
#        guest-30-start-unit.sh <unit> route <arm> <route> [masked]
set -u
unit=$1; mode=$2; shift 2
props=()
cmd=()
case "$mode" in
  probe)
    label=$1; shift
    cmd=(/var/tmp/za/guest-probe.sh "$label")
    ;;
  route)
    arm=$1; route=$2; shift 2
    cmd=(/var/tmp/za/guest-20-route.sh "$arm" "$route")
    ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac
if [ "${1:-}" = masked ]; then
  props+=(--property=InaccessiblePaths=/run/dbus/system_bus_socket)
fi
runuser -u the-account -- env XDG_RUNTIME_DIR=/run/user/1000 \
  DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
  systemd-run --user --unit="$unit" --slice=app.slice --property=RuntimeMaxSec=900 \
  "${props[@]}" -- "${cmd[@]}"
