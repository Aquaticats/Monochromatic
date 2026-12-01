#!/bin/sh
# /root/cells/c4-copies-kept-fresh.sh
# The copies kept fresh, as the owner's answer of 2026-11-30 puts it: a hook marks, a unit refreshes, and the
# unit prepares the way back's whole package transaction with pacman's --print at every refresh.
#
# What it shows, in this order:
#   1. the four files installed and the path unit waiting;
#   2. an upgrade that changes a package of the set, which the hook marks, which starts the unit, which
#      fetches what the repositories serve and prepares the transaction: the recorder is put one version
#      behind for one name, because no container can make a mirror publish a new version, and that is the
#      stand-in this cell uses and says so;
#   3. a copy taken out of the folder, which the next refresh reports as a transaction the way back could not
#      carry out, and then repairs from the package cache;
#   4. the same refresh with the container's own link down, which fetches nothing and replaces no copy.
#
# $1 is the folder holding the design's files this round prints.
set -eu

design=$1

pacman --sync --refresh --noconfirm >/dev/null
pacman --sync --noconfirm --needed networkmanager lib32-libnm >/dev/null

install -d -m 0755 /root/iwd-alone
cp "$design"/* /root/iwd-alone/
chmod 0755 /root/iwd-alone/the-copies /root/iwd-alone/the-libnm-stand-in

echo "=== the copy set, worked out by the design's own copy step"
sh /root/iwd-alone/the-copies
echo "the record beside the copies:"
cat /var/cache/iwd-alone-way-back/the-versions

echo
echo "=== the state the second moment leaves: the daemon gone, the stand-in in, both libraries gone"
pacman --remove --noconfirm networkmanager wpa_supplicant >/dev/null
sh /root/iwd-alone/the-libnm-stand-in >/dev/null
pacman --remove --noconfirm --nodeps --nodeps libnm lib32-libnm >/dev/null
printf 'pacman --query networkmanager: %s\n' "$(pacman --query networkmanager 2>&1 || true)"
printf 'pacman --query libnm: %s\n' "$(pacman --query libnm 2>&1 || true)"


echo
echo "=== the four files, in the places the design puts them"
# The service is ordered after network-online.target, which on this machine is reached by the design's own
# waiter.  This container carries systemd-networkd's waiter in that target instead, and networkd is not
# running here, so that waiter would hold the refresh until its own timeout: it is a property of the
# container and not of the design, and it is turned off.
systemctl disable --now systemd-networkd-wait-online.service 2>/dev/null || true
install -D -m 0755 /root/iwd-alone/mark-copies /usr/local/lib/iwd-alone/mark-copies
install -D -m 0755 /root/iwd-alone/refresh-copies /usr/local/lib/iwd-alone/refresh-copies
install -D -m 0644 /root/iwd-alone/iwd-alone-copies.hook /etc/pacman.d/hooks/iwd-alone-copies.hook
install -D -m 0644 /root/iwd-alone/iwd-alone-copies.path /etc/systemd/system/iwd-alone-copies.path
install -D -m 0644 /root/iwd-alone/iwd-alone-copies.service \
	/etc/systemd/system/iwd-alone-copies.service
systemctl daemon-reload
systemctl enable iwd-alone-copies.path
systemctl start iwd-alone-copies.path
printf 'iwd-alone-copies.path: %s\n' "$(systemctl is-active iwd-alone-copies.path)"
printf 'the marker: %s\n' "$([ -e /var/lib/iwd-alone/copies-wanted ] && echo present || echo absent)"

echo
echo "=== arm 1: an upgrade that changes a package of the set"
echo "the record is put one version behind for libnewt, which stands in for a mirror that has published a"
echo "newer one since the copies were made; nothing else about the transaction is staged"
sed --in-place 's/^libnewt .*/libnewt 0.52.25-1.1/' /var/cache/iwd-alone-way-back/the-versions
grep '^libnewt ' /var/cache/iwd-alone-way-back/the-versions
# A real transaction that changes a package of the set, built here and holding no file.
work=/root/upgrade
install -d -m 0755 "$work"
{
	printf 'pkgname = libnewt\n'
	printf 'pkgbase = libnewt\n'
	printf 'pkgver = 0.52.25-9.9\n'
	printf 'pkgdesc = stands in for a newer libnewt, so a real transaction moves a package of the set\n'
	printf 'url = none\n'
	printf 'builddate = %s\n' "$(date +%s)"
	printf 'packager = the design round of 2026-11-30\n'
	printf 'size = 0\n'
	printf 'arch = any\n'
	printf 'license = custom:none\n'
	printf 'provides = libnewt\n'
} >"$work/.PKGINFO"
( cd "$work" && bsdtar --create --format=pax --file - .PKGINFO |
	zstd --quiet --stdout >/root/libnewt-0.52.25-9.9-any.pkg.tar.zst )
pacman --upgrade --noconfirm /root/libnewt-0.52.25-9.9-any.pkg.tar.zst
echo "the marker the hook wrote:"
cat /var/lib/iwd-alone/copies-wanted
echo "the unit the path started:"
systemctl show --property=ActiveState --property=TriggeredBy iwd-alone-copies.service
# The refresh ends either by removing the marker or by failing, which leaves it.  The loop waits for the
# unit to leave `activating`, which is what `systemctl start` on a unit the path already started returns from
# at once, and gives up after four minutes.
waited=0
while [ "$(systemctl is-active iwd-alone-copies.service 2>&1)" = activating ]; do
	if [ "$waited" -ge 240 ]; then
		echo "the refresh is still running after four minutes"
		break
	fi
	sleep 1
	waited=$(( waited + 1 ))
done
echo "after the wait:"
systemctl show --property=ActiveState --property=Result iwd-alone-copies.service
echo "the refresh's own output, from the unit's journal:"
journalctl --unit=iwd-alone-copies.service --no-pager --output=cat --lines=200
echo "the line a person reads:"
cat /var/lib/iwd-alone/copies-readiness
echo "the copies are now:"
cat /var/cache/iwd-alone-way-back/the-versions
printf 'the marker after a refresh that finished: %s\n' \
	"$([ -e /var/lib/iwd-alone/copies-wanted ] && echo present || echo removed)"

echo
echo "=== arm 2: a copy taken out of the folder, which the next refresh reports and then repairs"
echo "the name is taken out of the machine first, as the orphan clean-up takes it, and then out of the"
echo "copies: a copy missing for a package that is still installed changes nothing, which the first run of"
echo "this arm showed"
pacman --remove --noconfirm libndp >/dev/null
printf 'pacman --query libndp: %s\n' "$(pacman --query libndp 2>&1 || true)"
rm -f /var/cache/iwd-alone-way-back/libndp-1.9-1.2-x86_64_v4.pkg.tar.zst
ls /var/cache/iwd-alone-way-back
systemctl start iwd-alone-copies.service || echo "the refresh answered $?"
echo "the refresh's own output:"
journalctl --unit=iwd-alone-copies.service --no-pager --output=cat --lines=60
echo "the line a person reads:"
cat /var/lib/iwd-alone/copies-readiness
echo "every refusal this machine has recorded:"
cat /var/lib/iwd-alone/copies-refused
echo "the copies hold every name of the set again:"
ls /var/cache/iwd-alone-way-back

echo
echo "=== arm 3: the same refresh with the container's own link down"
link=$(ip route show default | awk 'NR == 1 { print $5 }')
echo "the container's own link is $link; it is taken down"
# A name the machine does not have and whose file the package cache does not hold either, so bringing the
# copies current needs a download and nothing else will do.
pacman --remove --noconfirm libteam >/dev/null
printf 'pacman --query libteam: %s\n' "$(pacman --query libteam 2>&1 || true)"
rm -f /var/cache/iwd-alone-way-back/libteam-1.32-3.1-x86_64_v4.pkg.tar.zst
rm -f /var/cache/pacman/pkg/libteam-1.32-3.1-x86_64_v4.pkg.tar.zst
ip link set dev "$link" down
ip -4 route show default || true
printf 'a marker is written as a transaction writes it:\n'
printf 'marked %s\ntouched libteam\n' "$(date --iso-8601=seconds)" >/var/lib/iwd-alone/copies-wanted
# The service failed twice already, which is the bound its unit sets, so a person who has just brought the
# network back clears that before starting it again.
systemctl reset-failed iwd-alone-copies.service
set +e
systemctl start iwd-alone-copies.service 2>&1
offline=$?
set -e
echo "the start answered $offline"
echo "the refresh's own output:"
journalctl --unit=iwd-alone-copies.service --no-pager --output=cat --lines=40
echo "the line a person reads:"
cat /var/lib/iwd-alone/copies-readiness
printf 'the marker after a refresh that could not fetch: %s\n' \
	"$([ -e /var/lib/iwd-alone/copies-wanted ] && echo present || echo removed)"
printf 'the copies still hold %s package files, and libteam is not one of them:\n' \
	"$(ls /var/cache/iwd-alone-way-back/*.pkg.tar.zst | wc --lines)"
ls /var/cache/iwd-alone-way-back | grep libteam || echo "  no libteam copy"
printf 'the record still names libteam: %s\n' "$(grep --count '^libteam ' /var/cache/iwd-alone-way-back/the-versions)"
