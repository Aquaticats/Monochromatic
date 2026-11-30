#!/bin/sh
# /usr/local/bin/nmcli, a stand-in written for this run only.
# It prints fixed values and asks NetworkManager nothing: the network name and the passphrase below are
# made-up probe values, so no real name and no real secret is involved.  Every claim this run makes is
# about what iwd's own reader does with the bytes in the file, not about what nmcli prints.
case "$*" in
*--fields\ TYPE,NAME*) printf '802-11-wireless:probe-network\n' ;;
*psk-flags*) printf '0\n' ;;
*802-11-wireless.ssid*) printf 'probe-network\n' ;;
*802-11-wireless-security.psk*) printf ' \\probe\\ path9\n' ;;
*802-11-wireless.hidden*) printf 'yes\n' ;;
*ipv4.method*) printf 'auto\n' ;;
*ipv6.method*) printf 'auto\n' ;;
*) echo "stand-in nmcli: unexpected arguments: $*" >&2; exit 1 ;;
esac
