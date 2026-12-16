#!/bin/sh
# Runs INSIDE the console session's own control group (session-N.scope), as uid
# 1000, queued through the .bash_profile loop. This is the shape of the desktop's
# own interface: a session process of the owner's, not a run.
route=${1:?route}
log=/var/tmp/zp/results/routes.log
boot=$(cat /proc/sys/kernel/random/boot_id)
printf 'START arm=session-scope route=%s boot=%s cgroup=%s at=%s\n' \
  "$route" "$boot" "$(sed -n 's/^0:://p' /proc/self/cgroup)" "$(date --iso-8601=seconds)" >>"$log"
sync
case "$route" in
  reboot-dbussend) timeout 30 dbus-send --system --print-reply --dest=org.freedesktop.login1 \
      /org/freedesktop/login1 org.freedesktop.login1.Manager.Reboot boolean:true ;;
  *) echo "unknown route $route"; exit 2 ;;
esac
st=$?
printf 'RESULT arm=session-scope route=%s status=%s boot=%s at=%s\n' \
  "$route" "$st" "$(cat /proc/sys/kernel/random/boot_id)" "$(date --iso-8601=seconds)" >>"$log"
sync
