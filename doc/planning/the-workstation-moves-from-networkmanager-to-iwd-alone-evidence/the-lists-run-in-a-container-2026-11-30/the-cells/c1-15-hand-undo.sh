#!/bin/sh
# The hand undo, from a healthy machine: the way back with --force, then the removals, then the same list
# again (which must change nothing), then the switch once more (which is how iwd comes back).
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
echo '=== the hand undo'
sh /root/iwd-alone/the-hand-undo
echo "rc=$?"
echo '=== the state after the hand undo: NetworkManager carrying, the design gone'
sh /root/cells/state.sh
echo '=== the hand undo a second time'
sh /root/iwd-alone/the-hand-undo
echo "rc=$?"
sh /root/cells/state.sh
echo '=== the switch again, which is how iwd comes back after a hand undo'
sh /root/iwd-alone/the-switch
echo "rc=$?"
sh /root/cells/state.sh
