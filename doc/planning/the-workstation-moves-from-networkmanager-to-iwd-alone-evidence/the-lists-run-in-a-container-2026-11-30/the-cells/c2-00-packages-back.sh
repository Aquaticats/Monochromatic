#!/bin/sh
# The container's package set back to this machine's for the second arm: the removals of an earlier run of
# the arm would otherwise be the state this one starts in.
set -u
rm -f /var/lib/pacman/db.lck
pacman --sync --noconfirm --needed plasma-nm networkmanager-qt networkmanager-openvpn \
	networkmanager-vpn-plugin-openvpn libnma-gtk4 libnma-common networkmanager wpa_supplicant \
	modemmanager
echo "rc=$?"
pacman --query networkmanager wpa_supplicant plasma-nm networkmanager-qt modemmanager libndp
systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
	NetworkManager-dispatcher.service 2>/dev/null || true
systemctl enable NetworkManager.service NetworkManager-wait-online.service 2>/dev/null || true
sh /root/cells/00-reset.sh
