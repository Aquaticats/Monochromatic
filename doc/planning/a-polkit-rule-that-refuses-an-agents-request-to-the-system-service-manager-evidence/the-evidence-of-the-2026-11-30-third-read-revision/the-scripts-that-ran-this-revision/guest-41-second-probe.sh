#!/bin/sh
# Runs as za-second, inside the owner's control-group tree (started there with
# `sudo -n -u za-second` from a unit of the owner's account). Records the control
# group it is in, polkit's answer, and then either nothing or a reboot typed by
# name. Its log goes to a folder za-second can write, which the earlier round's
# probe did not have.
label=${1:?label}
out=/var/tmp/zp/results/probe-$label.log
exec >"$out" 2>&1
echo "PROBE_START $(date --iso-8601=seconds) label=$label"
echo "cgroup=$(sed -n 's/^0:://p' /proc/self/cgroup)"
echo "uid=$(id -u) user=$(id -un)"
pid=$$
starttime=$(sed 's/^.*) //' /proc/$$/stat | awk '{print $20}')
echo "pid=$pid starttime=$starttime"
echo "boot=$(cat /proc/sys/kernel/random/boot_id)"
for a in org.freedesktop.login1.reboot org.freedesktop.login1.reboot-multiple-sessions \
         org.freedesktop.login1.power-off org.freedesktop.systemd1.manage-units ; do
  pkcheck --action-id "$a" --process "$pid,$starttime,$(id -u)" >/var/tmp/zp/pk.$$ 2>&1
  printf 'pkcheck %s exit=%s %s\n' "$a" "$?" "$(tr '\n' ' ' </var/tmp/zp/pk.$$)"
done
echo "DISPLAY=$(printenv DISPLAY 2>/dev/null)"
echo "XDG_RUNTIME_DIR=$(printenv XDG_RUNTIME_DIR 2>/dev/null)"
echo "PROBE_DONE $(date --iso-8601=seconds) label=$label"
