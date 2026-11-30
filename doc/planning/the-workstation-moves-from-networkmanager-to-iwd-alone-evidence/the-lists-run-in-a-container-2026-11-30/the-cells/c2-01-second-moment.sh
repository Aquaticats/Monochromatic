#!/bin/sh
# The second moment, from the state the first boot under iwd alone leaves.
set -u
echo "=== the container's cache holds the installed libndp 1.9-1.2 here: its own network could not reach"
echo "=== a mirror in this session, so the file was put there by hand at the size the mirror serves"
echo '=== the state the boot left'
sh /root/cells/state.sh
echo '=== the second moment'
start=$(date +%s)
sh /root/iwd-alone/the-second-moment
echo "rc=$? after $(( $(date +%s) - start )) s"
echo '=== the state after it'
sh /root/cells/state.sh
echo '=== the copies it kept, with their sizes'
ls -l /var/cache/iwd-alone-way-back
echo '=== the names it computed'
cat /root/iwd-alone/the-copy-names
