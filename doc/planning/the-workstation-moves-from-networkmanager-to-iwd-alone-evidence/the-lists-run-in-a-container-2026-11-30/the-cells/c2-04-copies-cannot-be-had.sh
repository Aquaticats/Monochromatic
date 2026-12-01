#!/bin/sh
# The copies cannot be had at the installed version and the network is down: the second moment must refuse
# before it removes anything.
set -u
echo "=== the container's cache loses the installed libndp, and the container's own link goes down"
rm -f /var/cache/pacman/pkg/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst
rm -rf /var/cache/iwd-alone-way-back
ip link set dev eth0 down
ip -4 route flush dev eth0 2>/dev/null || true
echo '=== the second moment'
sh /root/iwd-alone/the-second-moment
echo "rc=$?"
echo '=== the state: NetworkManager must still be installed and masked'
sh /root/cells/state.sh
command -v NetworkManager
echo '=== the file goes back, so the next cell’s copy step needs no network'
cp /root/iwd-alone/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst /var/cache/pacman/pkg/
ip link set dev eth0 up
