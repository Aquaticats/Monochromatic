#!/bin/sh
# The switch, complete, and the next boot brings the link: the guard must log it and change nothing.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
echo '=== the state the switch left'
sh /root/cells/state.sh
