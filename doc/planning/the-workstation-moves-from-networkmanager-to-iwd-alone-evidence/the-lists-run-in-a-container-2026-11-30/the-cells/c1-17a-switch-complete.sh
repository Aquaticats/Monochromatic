#!/bin/sh
# The switch, complete, and the next boot has no link: the guard's main path, judged at boot with the
# route absent when the timer fires, which is the state finding 4 says was never run.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
echo '=== the state the switch left, at the end of its own boot'
sh /root/cells/state.sh
