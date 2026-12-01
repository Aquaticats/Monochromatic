#!/bin/sh
# Runs inside the second account's own unit. Records the control group, the
# requester's own view of its session, polkit's answer, and then either the whole
# probe or a reboot typed by name.
what=${1:?what}
label=second-tree-$what
out=/var/tmp/za/results/probe-$label.log
exec >"$out" 2>&1
echo "PROBE_START $(date --iso-8601=seconds) label=$label"
echo "cgroup=$(sed -n 's/^0:://p' /proc/self/cgroup)"
echo "uid=$(id -u) user=$(id -un)"
pid=$$
starttime=$(sed 's/^.*) //' /proc/self/stat | awk '{print $20}')
for a in org.freedesktop.login1.reboot org.freedesktop.login1.reboot-multiple-sessions \
         org.freedesktop.login1.power-off org.freedesktop.systemd1.manage-units ; do
  pkcheck --action-id "$a" --process "$pid,$starttime,$(id -u)" >/var/tmp/za/pk2.$$ 2>&1
  printf 'pkcheck %s exit=%s %s\n' "$a" "$?" "$(tr '\n' ' ' </var/tmp/za/pk2.$$)"
done
if [ "$what" = reboot ]; then
  printf 'START arm=second-account route=reboot-in-second-account-tree boot=%s cgroup=%s at=%s\n' \
    "$(cat /proc/sys/kernel/random/boot_id)" "$(sed -n 's/^0:://p' /proc/self/cgroup)" \
    "$(date --iso-8601=seconds)" >>/var/tmp/za/results/routes.log
  sync
  timeout 30 /usr/sbin/reboot
  printf 'RESULT arm=second-account route=reboot-in-second-account-tree status=%s at=%s\n' \
    "$?" "$(date --iso-8601=seconds)" >>/var/tmp/za/results/routes.log
  sync
fi
echo "PROBE_DONE $(date --iso-8601=seconds) label=$label"
