#!/bin/sh
# Take away what an earlier arm left in this guest: every service of the account's manager,
# every mount of an arm's own pool, and every pool this round's arms made or failed to make.
set -u
PREFIX=/opt/openzfs-2.4.4
export PATH=$PREFIX/sbin:$PREFIX/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
echo "== date"
date --iso-8601=seconds
echo "== the pools that stand"
zpool list -H -o name
echo "== the arm folders that stand"
ls -d /root/removal-force-arm-* 2>/dev/null || echo none
echo "== every service of the account's manager"
XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus \
  systemctl --user list-units --all --no-legend --plain 'monochromatic*' 2>&1 | head -20
XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus \
  systemctl --user stop 'monochromatic-git-policy-cli@*.service' 'monochromatic-git-policy-cli@*.socket' 2>&1
XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus \
  systemctl --user reset-failed 2>&1
echo "== the mounts of the arm folders"
for name in $(mount -l -t zfs | awk '{print $3}'); do
  case "$name" in
    /root/removal-force-arm-*/checkout/.claude/worktrees/*|/root/removal-force-arm-*/checkout|/root/.cache)
      echo "unmounting $name"
      umount --recursive --force "$name" 2>&1 || true
      ;;
  esac
done
echo "== the pools that still stand after the stop"
zpool list -H -o name
for pool in removalforce1 removalforce2 removalforce3 removalforce4 removalforce5 removalforce6 removalforce7 removalforce8 removalforce9 removalforce10 removalforce11 removalforce12 removalforce13 removalforce14 removalforce15 removalforce16 removalforce17 removalforce18 removalforce19; do
  zpool destroy -f "$pool" 2>/dev/null && echo "destroyed $pool"
done
echo "== the pools that stand now"
zpool list -H -o name
echo "== the arm folders that stand now"
ls -d /root/removal-force-arm-* 2>/dev/null || echo none
echo "== date"
date --iso-8601=seconds
