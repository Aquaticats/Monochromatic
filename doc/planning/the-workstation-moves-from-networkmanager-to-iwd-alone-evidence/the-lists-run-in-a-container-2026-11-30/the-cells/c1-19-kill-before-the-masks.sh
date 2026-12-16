#!/bin/sh
# The switch's list, killed in the state between its armed guard and its first mask: the one state where
# every daemon is still off the switch and nothing has been taken away.
set -u
sh /root/cells/00-reset.sh
echo "=== killed the moment the guard timer is enabled and NetworkManager is still unmasked, after step 5"
sh /root/cells/kill-at.sh timer-armed-and-nothing-masked-yet
