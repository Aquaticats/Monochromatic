#!/bin/sh
# Every package the switch and an orphan clean-up could remove is gone, the container's own link is down,
# and the copies are all that is left: the reinstall must work, and then the way back must finish.
set -u
echo '=== the orphan clean-up: the packages only NetworkManager needed, which an owner may remove'
pacman --query --unrequired --deps --quiet
orphans=$(pacman --query --unrequired --deps --quiet | grep -E '^(libndp|libnewt|libteam)$')
if [ -n "$orphans" ]; then
	pacman --remove --noconfirm $orphans
	echo "cleanup rc=$?"
fi
echo '=== the machine with no link at all'
ip link set dev eth0 down
ip -4 route flush dev eth0 2>/dev/null || true
ip -4 route show default | wc --lines
echo '=== the reinstall alone, with no network, from the copies'
start=$(date +%s)
sh /root/iwd-alone/way-back --packages-only
echo "rc=$? after $(( $(date +%s) - start )) s"
echo '=== the state after the reinstall alone'
sh /root/cells/state.sh
echo '=== the way back itself, with no network'
start=$(date +%s)
sh /root/iwd-alone/way-back --force
echo "rc=$? after $(( $(date +%s) - start )) s"
echo '=== the state after the way back'
sh /root/cells/state.sh
echo '=== the container link comes back for the next cell'
ip link set dev eth0 up
ip -4 route show default | wc --lines
