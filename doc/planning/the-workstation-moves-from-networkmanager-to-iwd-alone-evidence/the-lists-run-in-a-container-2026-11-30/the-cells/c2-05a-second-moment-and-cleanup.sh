#!/bin/sh
# The second moment, from the state the first boot under iwd alone leaves, then the orphan clean-up an
# owner may run.
set -u
echo '=== the state the boot left'
sh /root/cells/state.sh
echo '=== the second moment'
start=$(date +%s)
sh /root/iwd-alone/the-second-moment
echo "rc=$? after $(( $(date +%s) - start )) s"
echo '=== the orphan clean-up: the packages only NetworkManager needed, which an owner may remove'
orphans=$(pacman --query --unrequired --deps --quiet)
echo "$orphans"
if [ -n "$orphans" ]; then
	pacman --remove --noconfirm $orphans
	echo "cleanup rc=$?"
fi
echo '=== the state this boot ends in, ready for the next one'
sh /root/cells/state.sh
