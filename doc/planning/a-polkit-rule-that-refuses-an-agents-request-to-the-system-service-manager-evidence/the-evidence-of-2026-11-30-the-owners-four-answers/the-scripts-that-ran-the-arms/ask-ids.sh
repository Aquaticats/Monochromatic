#!/bin/bash
# Asks pkcheck for a set of action ids about the process named, one line per id.
# pkcheck without --allow-user-interaction reaches no authentication agent, so no
# dialog can stand for any line here.
set -u
label=$1
pid=$2
uid=${3:-1000}
which=${4:-all}
start=$(sed 's/^.*) //' "/proc/$pid/stat" | awk '{print $20}')
cgroup=$(awk -F: '$1 == "0" {print $3}' "/proc/$pid/cgroup")
echo "subject arm=$label pid=$pid uid=$uid cgroup=$cgroup"
ids_all="
org.freedesktop.login1.reboot
org.freedesktop.login1.reboot-multiple-sessions
org.freedesktop.login1.power-off
org.freedesktop.login1.power-off-multiple-sessions
org.freedesktop.login1.suspend
org.freedesktop.login1.suspend-multiple-sessions
org.freedesktop.login1.hibernate
org.freedesktop.login1.hibernate-multiple-sessions
org.freedesktop.login1.set-reboot-parameter
org.freedesktop.login1.set-reboot-to-firmware-setup
org.freedesktop.login1.set-reboot-to-boot-loader-menu
org.freedesktop.login1.set-reboot-to-boot-loader-entry
org.freedesktop.login1.halt
org.freedesktop.login1.reboot-ignore-inhibit
org.freedesktop.systemd1.manage-units
org.freedesktop.systemd1.manage-unit-files
org.freedesktop.policykit.exec
org.freedesktop.login1.manage
org.freedesktop.login1.set-user-linger
org.freedesktop.login1.lock-sessions
org.freedesktop.hostname1.set-hostname
org.freedesktop.timedate1.set-time
org.freedesktop.login1.inhibit-block-sleep
org.freedesktop.login1.set-self-linger
"
# The arm where every answer waits on a slow helper: only the twelve and the two ids
# that show what happens to a listed id outside them and to one outside the list.
ids_short="
org.freedesktop.login1.reboot
org.freedesktop.login1.reboot-multiple-sessions
org.freedesktop.login1.power-off
org.freedesktop.login1.power-off-multiple-sessions
org.freedesktop.login1.suspend
org.freedesktop.login1.suspend-multiple-sessions
org.freedesktop.login1.hibernate
org.freedesktop.login1.hibernate-multiple-sessions
org.freedesktop.login1.set-reboot-parameter
org.freedesktop.login1.set-reboot-to-firmware-setup
org.freedesktop.login1.set-reboot-to-boot-loader-menu
org.freedesktop.login1.set-reboot-to-boot-loader-entry
org.freedesktop.systemd1.manage-units
org.freedesktop.login1.inhibit-block-sleep
"
if [ "$which" = short ]; then ids=$ids_short; else ids=$ids_all; fi
for action in $ids; do
  pkcheck --action-id "$action" --process "$pid,$start,$uid" >/dev/null 2>&1
  echo "pkcheck arm=$label action=$action exit=$?"
done
