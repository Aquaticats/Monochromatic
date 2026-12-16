#!/bin/sh
# The cell finding 1 names: after a way back has fired, the page tells the owner to run the switch's
# commands once more.  The list must complete, not stop at `enable iwd.service` on a masked unit.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch once, then the guard with no link, which is a way back firing'
sh /root/iwd-alone/the-switch
echo "switch rc=$?"
sh /root/iwd-alone/way-back
echo "way-back rc=$?"
echo '=== the state the way back left: iwd masked, so `enable iwd.service` used to be refused here'
sh /root/cells/state.sh
echo '=== the switch again, as the page tells the owner after a way back'
sh /root/iwd-alone/the-switch
echo "second switch rc=$?"
echo '=== the state after the second switch'
sh /root/cells/state.sh
