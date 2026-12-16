#!/bin/sh
# /root/setup.sh, run inside the container by arm-c3.sh before a cell: the container's packages, and the
# one fixture detail the package manager needs.
#
# The image's `cachyos-v4` list starts with a mirror that answers 404 for the files its own database names
# (`lib32-glibc` and `lib32-gcc-libs`, read at 2026-11-30T15:43-05:00), so `lib32-libnm` cannot be
# installed from it.  This points that one entry at a mirror that answers 200.  It is a property of the
# mirror and not of the design, and the packages it installs are the versions this machine has.
set -eu

sed --in-place \
	's|^Server = https://cdn77.cachyos.org/repo/\$arch_v4/\$repo|Server = https://us.cachyos.org/repo/$arch_v4/$repo|' \
	/etc/pacman.d/cachyos-v4-mirrorlist
grep --extended-regexp '^Server' /etc/pacman.d/cachyos-v4-mirrorlist

pacman --sync --refresh --noconfirm >/dev/null
pacman --sync --noconfirm --needed iwd networkmanager >/dev/null
# strace is the container's own, and this round's copies-swap cell traces the one rename the refresh makes.
pacman --sync --noconfirm --needed strace >/dev/null
pacman --query iwd networkmanager ell
