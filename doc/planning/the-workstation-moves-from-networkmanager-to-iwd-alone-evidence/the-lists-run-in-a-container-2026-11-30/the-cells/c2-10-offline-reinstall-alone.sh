#!/bin/sh
# The claim finding 3 rests on, as one cell: the packages the second moment removes, the orphan clean-up an
# owner may run after them, the container's own link down, and then the reinstall from the copies.
set -u
rm -f /var/lib/pacman/db.lck
sh /root/cells/00-reset.sh >/dev/null 2>&1
echo '=== the switch, complete, so the copies are made from a machine in the state they are for'
sh /root/iwd-alone/the-switch >/dev/null 2>&1
echo "switch rc=$?"
sh /root/cells/fixture-route.sh up >/dev/null
echo '=== the copies'
sh /root/iwd-alone/the-copies
echo "copies rc=$?"
echo '=== the two removal stages'
pacman --remove --noconfirm plasma-nm networkmanager-qt networkmanager-openvpn \
	networkmanager-vpn-plugin-openvpn libnma-gtk4 libnma-common >/dev/null 2>&1
echo "stage one rc=$?"
pacman --remove --noconfirm networkmanager wpa_supplicant >/dev/null 2>&1
echo "stage two rc=$?"
echo "=== the three libraries marked as this machine marks them: installed as a dependency, and this"
echo "=== container's earlier reinstall from package files left them explicit"
pacman --database --asdeps libndp libnewt libteam
for p in libndp libnewt libteam; do
	printf '%s: %s\n' "$p" "$(pacman --query --info $p | sed -n 's/^Install Reason *: *//p')"
done
echo '=== the orphan clean-up'
orphans=$(pacman --query --unrequired --deps --quiet)
echo "$orphans"
if [ -n "$orphans" ]; then
	pacman --remove --noconfirm $orphans >/dev/null 2>&1
	echo "cleanup rc=$?"
fi
echo "=== what is installed now: $(pacman --query networkmanager wpa_supplicant 2>&1 | tr '\n' ' ')"
echo '=== the container link down'
ip link set dev eth0 down
ip -4 route flush dev eth0 2>/dev/null || true
ip -4 route show default | wc --lines
echo '=== the reinstall, from the copies, with no network'
start=$(date +%s)
sh /root/iwd-alone/way-back --packages-only
echo "reinstall rc=$? after $(( $(date +%s) - start )) s"
echo "=== installed now: $(pacman --query networkmanager wpa_supplicant libndp libnewt libteam libnm 2>&1 | tr '\n' ' ')"
echo '=== the way back itself'
sh /root/iwd-alone/way-back --force
echo "way-back rc=$?"
sh /root/cells/state.sh
ip link set dev eth0 up
