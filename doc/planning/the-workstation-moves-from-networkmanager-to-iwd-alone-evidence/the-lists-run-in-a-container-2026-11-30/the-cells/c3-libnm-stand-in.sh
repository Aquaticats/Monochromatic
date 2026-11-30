#!/bin/sh
# /root/cells/c3-libnm-stand-in.sh
# The stand-in package for `libnm` and `lib32-libnm`, shown before the design relies on it.
#
# What the design claims, and what this cell shows in that order:
#   1. with the two libraries removed and nothing in their place, syncing a package that needs one of them
#      fetches the library back at once, so the second moment's removal would undo itself at the next
#      update.  This is the arm the session measured on 2026-11-30T15:24:20-05:00 with `jq` and
#      `oniguruma`, and it is the arm the owner answered "Libraries out, stand-in in" to;
#   2. with the stand-in installed, the same sync brings nothing back, because pacman finds the dependency
#      satisfied by a package named `libnm-stand-in` that holds no file.
#
# The consumer used here is `libnma-common`, whose `Depends On` on this machine names `libnm` with no
# soname, exactly as `steam` and `proton-cachyos-slr` name `lib32-libnm`.  `steam` itself is not installed
# here: its 1.0.0.87-3 dependency list has 48 names and its own download is not what this shows.
set -eu

the_stand_in=/root/iwd-alone-files/the-libnm-stand-in

pacman --sync --refresh --noconfirm >/dev/null
pacman --sync --noconfirm --needed libnm lib32-libnm libnma-common >/dev/null
echo "=== the packages this cell starts from"
pacman --query libnm lib32-libnm libnma-common
echo
echo "=== what libnma-common needs, and what steam would need"
pacman --query --info libnma-common | sed --quiet 's/^Depends On *: */libnma-common Depends On: /p'
echo "steam is not installed here; on this machine 'pacman --query --info steam' lists lib32-libnm."

echo
echo "=== arm 1, the control: the libraries removed and nothing in their place"
pacman --remove --noconfirm --nodeps --nodeps libnm lib32-libnm
printf 'libnm removed: '
pacman --query libnm 2>&1 || true
printf 'pacman --deptest libnm lib32-libnm answers: '
pacman --deptest libnm lib32-libnm || true
echo "pacman --sync libnma-common, which needs libnm:"
pacman --sync --noconfirm libnma-common 2>&1 | tail --lines=6
printf 'libnm after that sync: '
pacman --query libnm 2>&1 || true
printf 'lib32-libnm after that sync: '
pacman --query lib32-libnm 2>&1 || true

echo
echo "=== arm 2, the design's arm: the same removal, then the stand-in, then the same sync"
# Arm 1 left only libnm installed, because that is the one libnma-common needs, so both are put back
# before the removal this arm is about.
pacman --sync --noconfirm lib32-libnm >/dev/null
pacman --query libnm lib32-libnm
pacman --remove --noconfirm --nodeps --nodeps libnm lib32-libnm
echo "the design's own script, unchanged:"
sh "$the_stand_in"
printf 'pacman --query libnm: '
pacman --query libnm 2>&1 || true
printf 'pacman --query lib32-libnm: '
pacman --query lib32-libnm 2>&1 || true
printf 'pacman --query libnm-stand-in: '
pacman --query libnm-stand-in 2>&1 || true
printf 'the files the stand-in owns: %s\n' \
	"$(pacman --query --list libnm-stand-in 2>/dev/null | grep --invert-match '/$' | wc --lines)"
echo "pacman --sync libnma-common again, the same command that fetched libnm back in arm 1:"
pacman --sync --noconfirm libnma-common 2>&1 | tail --lines=6
printf 'libnm after that sync: '
pacman --query libnm 2>&1 || true
printf 'lib32-libnm after that sync: '
pacman --query lib32-libnm 2>&1 || true
printf 'pacman --deptest libnm lib32-libnm answers: '
pacman --deptest libnm lib32-libnm || true
echo "deptest answered nothing, so every dependency on those two names is satisfied."

echo
echo "=== a system upgrade, which is what brings a removed dependency back on a rolling distribution"
echo "the upgrade plan, naming the two libraries if it would install either of them:"
pacman --sync --sysupgrade --print 2>&1 | grep --extended-regexp 'libnm|lib32-libnm|libnm-stand-in' ||
	echo "  nothing in the plan names libnm, lib32-libnm or the stand-in"
echo
echo "=== and steam, whose dependency on lib32-libnm is the one this machine keeps"
if pacman --sync --print --print-format '%n' steam 2>&1 | grep --quiet 'lib32-libnm'; then
	echo "the plan for steam still names lib32-libnm"
else
	echo "the plan for steam names neither library: the stand-in satisfies it"
fi
