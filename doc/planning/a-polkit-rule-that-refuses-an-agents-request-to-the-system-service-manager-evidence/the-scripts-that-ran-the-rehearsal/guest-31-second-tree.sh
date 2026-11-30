#!/bin/bash
# Runs a command in the second account's own control-group tree, through that
# account's own user manager: user-1001.slice/user@1001.service/app.slice/...
# usage: guest-31-second-tree.sh <unit> probe|reboot
set -u
unit=$1; what=$2
runuser -u the-second-account -- env XDG_RUNTIME_DIR=/run/user/1001 \
  DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1001/bus \
  systemd-run --user --unit="$unit" --slice=app.slice --property=RuntimeMaxSec=900 \
  -- /var/tmp/za/guest-32-second-worker.sh "$what"
