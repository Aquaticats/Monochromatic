#!/bin/sh
# After a boot: wait for the guard, print what it did, and print the state it left.
set -u
sh /root/cells/wait-guard.sh
echo '--- the state after this boot and the guard'
sh /root/cells/state.sh
