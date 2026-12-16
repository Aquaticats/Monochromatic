#!/bin/sh
# Runs inside the second account's own unit. Records the control group, polkit's
# answer, and then either nothing or a reboot typed by name.
what=${1:?what}
label=second-tree-$what
out=/var/tmp/zp/results/probe-$label.log
exec >"$out" 2>&1
echo "PROBE_START $(date --iso-8601=seconds) label=$label"
echo "cgroup=$(sed -n 's/^0:://p' /proc/self/cgroup)"
echo "uid=$(id -u) user=$(id -un)"
pid=$$
starttime=$(sed 's/^.*) //' /proc/$$/stat | awk '{print $20}')
echo "boot=$(cat /proc/sys/kernel/random/boot_id)"
for a in org.freedesktop.login1.reboot org.freedesktop.login1.reboot-multiple-sessions \
         org.freedesktop.login1.power-off org.freedesktop.systemd1.manage-units ; do
  pkcheck --action-id "$a" --process "$pid,$starttime,$(id -u)" >/var/tmp/zp/pk.$$ 2>&1
  printf 'pkcheck %s exit=%s %s\n' "$a" "$?" "$(tr '\n' ' ' </var/tmp/zp/pk.$$)"
done
if [ "$what" = reboot ]; then
  printf 'START arm=second-account route=reboot-in-second-account-tree boot=%s cgroup=%s at=%s\n' \
    "$(cat /proc/sys/kernel/random/boot_id)" "$(sed -n 's/^0:://p' /proc/self/cgroup)" \
    "$(date --iso-8601=seconds)" >>/var/tmp/zp/results/routes.log
  sync
  timeout 30 /usr/sbin/reboot
  printf 'RESULT arm=second-account route=reboot-in-second-account-tree status=%s boot=%s at=%s\n' \
    "$?" "$(cat /proc/sys/kernel/random/boot_id)" "$(date --iso-8601=seconds)" >>/var/tmp/zp/results/routes.log
  sync
fi
echo "PROBE_DONE $(date --iso-8601=seconds) label=$label"
