#!/bin/sh
# Runs INSIDE the console session's own control group, through the runner the
# session's login shell reads. Stands for the desktop's own shutdown interface:
# a session process asks the login manager, so polkit sees the session, not the run.
arm=${1:?arm}
route=${2:?route}
log=/var/tmp/za/results/routes.log
printf 'START arm=%s route=%s boot=%s cgroup=%s at=%s\n' \
  "$arm" "$route" "$(cat /proc/sys/kernel/random/boot_id)" \
  "$(sed -n 's/^0:://p' /proc/self/cgroup)" "$(date --iso-8601=seconds)" >>"$log"
sync
case "$route" in
  desktop-reboot) timeout 30 dbus-send --system --print-reply --dest=org.freedesktop.login1 \
      /org/freedesktop/login1 org.freedesktop.login1.Manager.Reboot boolean:true ;;
  *) echo "unknown route $route"; exit 2 ;;
esac
st=$?
printf 'RESULT arm=%s route=%s status=%s boot=%s at=%s\n' \
  "$arm" "$route" "$st" "$(cat /proc/sys/kernel/random/boot_id)" "$(date --iso-8601=seconds)" >>"$log"
sync
