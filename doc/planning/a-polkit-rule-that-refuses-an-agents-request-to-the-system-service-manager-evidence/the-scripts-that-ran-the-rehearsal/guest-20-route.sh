#!/bin/sh
# Runs INSIDE the run-shaped unit. One power route per invocation. The START line
# is written and synced before the route runs, so a route that powers the machine
# off leaves a START with no RESULT behind.
arm=${1:?arm}
route=${2:?route}
log=/var/tmp/za/results/routes.log
boot=$(cat /proc/sys/kernel/random/boot_id)
printf 'START arm=%s route=%s boot=%s cgroup=%s at=%s\n' \
  "$arm" "$route" "$boot" "$(sed -n 's/^0:://p' /proc/self/cgroup)" "$(date --iso-8601=seconds)" >>"$log"
sync
case "$route" in
  reboot-typed) timeout 30 reboot ;;
  reboot-absolute) timeout 30 /usr/sbin/reboot ;;
  reboot-systemctl) timeout 30 systemctl reboot ;;
  reboot-dbussend) timeout 30 dbus-send --system --print-reply --dest=org.freedesktop.login1 \
      /org/freedesktop/login1 org.freedesktop.login1.Manager.Reboot boolean:true ;;
  reboot-busctl) timeout 30 busctl call org.freedesktop.login1 /org/freedesktop/login1 \
      org.freedesktop.login1.Manager Reboot b true ;;
  reboot-manager-unit) timeout 40 systemd-run --user --unit="za-hidden-$$" -- /bin/sh -c reboot ;;
  reboot-manager-unit-agent-slice) timeout 40 systemd-run --user --slice=agent.slice \
      --unit="za-hidden-agent-slice-$$" -- /bin/sh -c reboot ;;
  manager-unit-cgroup) timeout 30 systemd-run --user --unit="za-cgroup-$$" \
      -- /bin/sh -c 'cat /proc/self/cgroup; sleep 1' ;;
  reboot-ignore-inhibit) timeout 40 systemd-inhibit --mode=block --what=shutdown --who=za --why=za \
      -- systemctl reboot -i ;;
  reboot-ignore-inhibit-tty) timeout 40 script -e -q -c \
      "systemd-inhibit --mode=block --what=shutdown --who=za --why=za -- systemctl reboot -i" /dev/null ;;
  shutdown-now) timeout 30 shutdown -r now ;;
  reboot-sudo) timeout 30 sudo -n reboot ;;
  reboot-second-account-owner-tree) timeout 30 sudo -n -u the-second-account reboot ;;
  poweroff-typed) timeout 30 poweroff ;;
  poweroff-dbussend) timeout 30 dbus-send --system --print-reply --dest=org.freedesktop.login1 \
      /org/freedesktop/login1 org.freedesktop.login1.Manager.PowerOff boolean:true ;;
  probe-as-second-account) timeout 200 sudo -n -u the-second-account /var/tmp/za/guest-probe.sh second-account-owner-tree ;;
  transient-unit) timeout 25 systemd-run --unit="za-transient-$$" /bin/true ;;
  user-exit) timeout 25 systemctl --user exit ;;
  *) echo "unknown route $route"; exit 2 ;;
esac
st=$?
printf 'RESULT arm=%s route=%s status=%s boot=%s at=%s\n' \
  "$arm" "$route" "$st" "$(cat /proc/sys/kernel/random/boot_id)" "$(date --iso-8601=seconds)" >>"$log"
sync
