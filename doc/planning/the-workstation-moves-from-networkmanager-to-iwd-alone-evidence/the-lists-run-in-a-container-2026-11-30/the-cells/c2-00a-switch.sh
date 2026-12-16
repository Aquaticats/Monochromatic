#!/bin/sh
# The switch, run from a machine this design has not touched.  The arm boots afterwards, because the second
# moment's own first line asks for the state a *boot* leaves and not the state the switch's list leaves.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
echo "rc=$?"
