#!/bin/sh
# /root/cells/c4-way-back-beside-the-stand-in.sh
# The way back's package transaction beside the stand-in package: the blocking finding of the fourth gate
# read, as a run.
#
# The container holds the shape the finding is about:
#   a package that needs the name `lib32-libnm` (`lib32-consumer`, built here, standing in for `steam` and
#   `proton-cachyos-slr`, whose 48 dependencies are not what this shows), the stand-in package installed,
#   NetworkManager's packages gone, the copies on disk, and the container's own link down.
#
# Two arms, in this order:
#   1. the control: the way back the page printed before this round, which removes the stand-in first with the
#      dependency check on.  pacman refuses it, and neither the guard nor the hand undo can then put
#      NetworkManager back;
#   2. the way back this round prints, which installs the copies first and removes the stand-in after them.
#
# $1 is the way back's script as the page printed it before this round (the-designs-files/
# way-back-before-this-round) and $2 the folder holding the files this round prints.
set -eu

before=$1
after=$2

pacman --sync --refresh --noconfirm >/dev/null

echo "=== the packages this cell starts from"
pacman --query --info networkmanager 2>/dev/null | sed --quiet 's/^Depends On *: */networkmanager needs: /p'

# A package that needs the 32-bit library by name, which is the shape `steam` and `proton-cachyos-slr` have.
work=/root/consumer
install -d -m 0755 "$work"
{
	printf 'pkgname = lib32-consumer\n'
	printf 'pkgbase = lib32-consumer\n'
	printf 'pkgver = 1.0-1\n'
	printf 'pkgdesc = a stand-in for a package that needs lib32-libnm by name, as steam does\n'
	printf 'url = none\n'
	printf 'builddate = %s\n' "$(date +%s)"
	printf 'packager = the design round of 2026-11-30\n'
	printf 'size = 0\n'
	printf 'arch = any\n'
	printf 'license = custom:none\n'
	printf 'depend = lib32-libnm\n'
} >"$work/.PKGINFO"
( cd "$work" && bsdtar --create --format=pax --file - .PKGINFO |
	zstd --quiet --stdout >/root/lib32-consumer-1.0-1-any.pkg.tar.zst )
pacman --upgrade --noconfirm /root/lib32-consumer-1.0-1-any.pkg.tar.zst
printf 'what needs lib32-libnm now: '
pacman --query --info lib32-libnm | sed --quiet 's/^Required By *: */[/p' | sed -e 's/$/]/'

echo
echo "=== the copy set, worked out by the design's own copy step"
install -d -m 0755 /root/iwd-alone
cp "$after"/* /root/iwd-alone/
chmod 0755 /root/iwd-alone/the-copies
sh /root/iwd-alone/the-copies
ls /var/cache/iwd-alone-way-back

echo
echo "=== the state the second moment leaves: the daemon gone, the stand-in in, both libraries gone"
pacman --remove --noconfirm networkmanager wpa_supplicant >/dev/null
chmod 0755 /root/iwd-alone/the-libnm-stand-in
sh /root/iwd-alone/the-libnm-stand-in >/dev/null
pacman --remove --noconfirm --nodeps --nodeps libnm lib32-libnm >/dev/null
printf 'NetworkManager program: %s\n' "$(command -v NetworkManager || echo none)"
printf 'libnm-stand-in: %s\n' "$(pacman --query libnm-stand-in)"
printf 'pacman --deptest libnm lib32-libnm answers: %s\n' \
	"$(pacman --deptest libnm lib32-libnm || true)"
link=$(ip route show default | awk 'NR == 1 { print $5 }')
echo "the container's own link is $link; it is taken down, so no arm can fetch anything"
ip link set dev "$link" down
ip -4 route show default || true
printf 'the copies hold %s package files and the record %s names\n' \
	"$(ls /var/cache/iwd-alone-way-back/*.pkg.tar.zst | wc --lines)" \
	"$(wc --lines </var/cache/iwd-alone-way-back/the-set)"

echo
echo "=== arm 1, the control: the way back the page printed before this round, which removes the stand-in first"
set +e
sh "$before" --packages-only 2>&1
control=$?
set -e
echo "arm 1 answered $control"
printf 'NetworkManager program after arm 1: %s\n' "$(command -v NetworkManager || echo none)"
printf 'libnm-stand-in after arm 1: %s\n' "$(pacman --query libnm-stand-in 2>&1 || true)"

echo
echo "=== arm 2, the way back this round prints: the copies first, the stand-in after them"
set +e
sh "$after/way-back" --packages-only 2>&1
mended=$?
set -e
echo "arm 2 answered $mended"
printf 'NetworkManager program after arm 2: %s\n' "$(command -v NetworkManager || echo none)"
printf 'pacman --query after arm 2:\n'
pacman --query networkmanager wpa_supplicant libnm lib32-libnm 2>&1 || true
printf 'libnm-stand-in after arm 2: %s\n' "$(pacman --query libnm-stand-in 2>&1 || true)"
printf 'pacman --deptest libnm lib32-libnm answers: %s\n' \
	"$(pacman --deptest libnm lib32-libnm || true)"
echo "a name nothing satisfies would be printed above; nothing is, so every dependency is satisfied"
