#!/bin/sh
# The guard's window is over and iwd has brought no route: nothing is judged, and the one word that does
# put NetworkManager back is --force.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
printf '5\n' >/var/lib/iwd-alone/boots-judged
echo '=== the guard with its window of five over and no link'
sh /root/iwd-alone/way-back
echo "rc=$?"
echo '=== the state: still iwd masked off? no, still iwd enabled and NetworkManager masked'
sh /root/cells/state.sh
echo '=== the same script with --force, which is what the page tells the owner to run here'
sh /root/iwd-alone/way-back --force
echo "rc=$?"
echo '=== the state after --force'
sh /root/cells/state.sh
