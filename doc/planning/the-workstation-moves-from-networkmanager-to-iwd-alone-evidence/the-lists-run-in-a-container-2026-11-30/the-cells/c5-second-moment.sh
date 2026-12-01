#!/bin/sh
# /root/cells/c5-second-moment.sh
# The second moment's own list, in its final text, from the state the page names as its start: iwd carrying the
# link, NetworkManager masked, iwd's network file and this design's record of it in place, and the copies not yet
# made.  Two arms in one run:
#
#   a  the whole list, to its read-back, which answers 0 for the first time in a container
#   b  a second run of it from the same state, with the copy step made to refuse (the link down and a package the
#      set needs not in the cache), so that the machine is left as it was before the first removal
#
# The container has no `plasma-nm`, `networkmanager-qt`, `networkmanager-openvpn`,
# `networkmanager-vpn-plugin-openvpn`, `libnma-gtk4` or `libnma-common`, which the list's step 3 removes, and no
# `modemmanager`: they are installed here, because a list that names packages it cannot find stops at the name and
# would show nothing about the moment.  `lib32-libnm` is not installed, and that is on purpose: the container is
# then the machine this design's copy step and removal step have to cope with when the 32-bit library is absent.
set -eu

design=/root/iwd-alone
files=/root/iwd-alone-files
copies=/var/cache/iwd-alone-way-back

install_the_state() {
	sh /root/cells/00-reset.sh >/dev/null
	install -d -m 0755 "$design"
	cp "$files"/* "$design"/
	install -D -m 0755 "$design"/way-back /usr/local/lib/iwd-alone/way-back
	install -D -m 0755 "$design"/wait-online /usr/local/lib/iwd-alone/wait-online
	install -D -m 0755 "$design"/move-secret /usr/local/lib/iwd-alone/move-secret
	install -D -m 0755 "$design"/mark-copies /usr/local/lib/iwd-alone/mark-copies
	install -D -m 0755 "$design"/refresh-copies /usr/local/lib/iwd-alone/refresh-copies
	install -D -m 0644 "$design"/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
	install -D -m 0644 "$design"/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
	install -D -m 0644 "$design"/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
	systemctl daemon-reload
	if ! ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf 2>/dev/null; then
		umount /etc/resolv.conf 2>/dev/null || true
		rm -f /etc/resolv.conf
		ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf
	fi
	install -d -m 0700 /var/lib/iwd
	printf '[Security]\nPassphrase=made-up-passphrase\n' >/var/lib/iwd/probe-network.psk
	chmod 0600 /var/lib/iwd/probe-network.psk
	install -d -m 0700 /var/lib/iwd-alone
	printf '%s\n' /var/lib/iwd/probe-network.psk >/var/lib/iwd-alone/moved-file
	chmod 0600 /var/lib/iwd-alone/moved-file
	install -D -m 0644 "$design"/main.conf /etc/iwd/main.conf
	systemctl mask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service
	systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer
	systemctl unmask --runtime iwd.service 2>/dev/null || true
	systemctl daemon-reload
	rm -rf /var/cache/iwd-alone-way-back
}

echo "=== the packages the list names, installed so that its removals have something to remove"
pacman --sync --noconfirm --needed plasma-nm networkmanager-qt networkmanager-openvpn \
	networkmanager-vpn-plugin-openvpn libnma-gtk4 libnma-common modemmanager >/dev/null
pacman --query plasma-nm networkmanager-qt networkmanager-openvpn networkmanager-vpn-plugin-openvpn \
	libnma-gtk4 libnma-common networkmanager wpa_supplicant libnm modemmanager | sed --expression='s/^/  /'
printf 'lib32-libnm on this machine: %s\n' "$(pacman --query lib32-libnm 2>&1 || true)"
printf 'steam and proton-cachyos-slr: %s\n' \
	"$(pacman --query steam proton-cachyos-slr 2>&1 | tr '\n' ' ')"

echo
echo "=== the link the copy step needs, up on the fixture device"
printf '1\n' >/etc/iwd-alone-fixtures/carrier
printf '1\n' >/etc/iwd-alone-fixtures/route
sh /root/cells/fixture-route.sh up

echo
echo "=== arm a: the second moment, whole, from the state the page names"
install_the_state
sh /root/cells/state.sh
set +e
sh "$design"/the-second-moment
rc=$?
set -e
echo "the second moment answered $rc"
echo
echo "=== the state it leaves"
sh /root/cells/state.sh
printf 'NetworkManager program: %s\n' "$(command -v NetworkManager || echo none)"
printf 'the stand-in: %s\n' "$(pacman --query libnm-stand-in 2>&1)"
printf 'pacman --deptest libnm lib32-libnm answers: [%s]\n' "$(pacman --deptest libnm lib32-libnm 2>&1)"
printf 'the copies: %s package files\n' "$(find "$copies" -name '*.pkg.tar.zst' | wc --lines)"
printf 'the five files that keep them fresh:\n'
for file in /etc/pacman.d/hooks/iwd-alone-copies.hook /etc/systemd/system/iwd-alone-copies.path \
	/etc/systemd/system/iwd-alone-copies.service /usr/local/lib/iwd-alone/mark-copies \
	/usr/local/lib/iwd-alone/refresh-copies; do
	printf '  %s %s\n' "$(stat --format '%a' "$file")" "$file"
done
echo "--- and the way back's own transaction, from the copies, over this state:"
set +e
sh /usr/local/lib/iwd-alone/way-back --packages-only
echo "way-back --packages-only answered $?"
set -e
pacman --query networkmanager wpa_supplicant libnm 2>&1 | sed --expression='s/^/  /'

echo
echo "=== arm b: a second run, with the copy step made to refuse"
install_the_state
echo "the copy step's first name is taken out of the package cache, and the link is taken down, so that the"
echo "fetch it would fall back on cannot happen: that is the step made to fail"
rm -f /var/cache/pacman/pkg/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst
printf 'the cache holds these libndp files: [%s]\n' \
	"$(find /var/cache/pacman/pkg -maxdepth 1 -name 'libndp-*' -printf '%f ')"
ip link set dev eth0 down
printf 'the container link: %s default route(s)\n' "$(ip -4 route show default | wc --lines)"
set +e
sh "$design"/the-second-moment
rc=$?
set -e
echo "the second moment answered $rc"
ip link set dev eth0 up
echo
echo "=== the state that leaves: nothing removed, because the copy step comes before the first removal"
sh /root/cells/state.sh
printf 'NetworkManager program: %s\n' "$(command -v NetworkManager || echo none)"
printf 'the copies: %s package files\n' "$(find "$copies" -name '*.pkg.tar.zst' 2>/dev/null | wc --lines)"
