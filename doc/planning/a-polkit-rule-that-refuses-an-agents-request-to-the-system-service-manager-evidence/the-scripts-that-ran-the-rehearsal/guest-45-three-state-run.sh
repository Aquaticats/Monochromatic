#!/bin/sh
# One arm of the three-state probe: prints what polkit answered for this process.
who=${1:?who}
st=$(sed 's/^.*) //' /proc/$$/stat | awk '{print $20}')
pkcheck --action-id org.freedesktop.login1.reboot --process "$$,$st,$(id -u)" >/dev/null 2>&1
printf '%s uid=%s cgroup=%s pkcheck-exit=%s\n' "$who" "$(id -u)" "$(sed -n 's/^0:://p' /proc/self/cgroup)" "$?" >>/var/tmp/za/results/three-state.log
