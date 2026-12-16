#!/bin/sh
# The positive control for the offline reinstall: with one copy missing and no network, the reinstall must
# fail and change nothing.  Then the same command with the copy back must work.
set -u
echo '=== the packages removed again, and one copy taken away'
pacman --remove --noconfirm networkmanager wpa_supplicant
pacman --remove --noconfirm libndp libnewt libteam
ip link set dev eth0 down
ip -4 route flush dev eth0 2>/dev/null || true
rm -f /var/cache/iwd-alone-way-back/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst
ls /var/cache/iwd-alone-way-back
echo '=== the reinstall with the copy gone: it must fail and install nothing'
sh /root/iwd-alone/way-back --packages-only
echo "rc=$?"
command -v NetworkManager || echo 'NetworkManager is absent, so nothing was installed'
echo '=== the copy put back, still with no network: the same command must work'
cp /var/cache/pacman/pkg/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst /var/cache/iwd-alone-way-back/
sh /root/iwd-alone/way-back --packages-only
echo "rc=$?"
pacman --query networkmanager wpa_supplicant libndp libnewt libteam
ip link set dev eth0 up
