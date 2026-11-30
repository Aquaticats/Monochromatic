#!/bin/sh
# A way back that was killed after it began taking things away left its marker: the next run must finish
# it at once, without waiting its bound again.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
echo '=== stop iwd, as a way back that was killed after handing the radio over would have'
systemctl disable --now iwd.service
systemctl disable iwd-wait-online.service
printf 'started somewhere before this boot\n' >/var/lib/iwd-alone/way-back-in-progress
echo '=== the state the killed run left'
sh /root/cells/state.sh
echo '=== the guard'
start=$(date +%s)
sh /root/iwd-alone/way-back
echo "rc=$? after $(( $(date +%s) - start )) s"
echo '=== the state after'
sh /root/cells/state.sh
