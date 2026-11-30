#!/bin/sh
# Everything about this machine's state that the switch is meant to set, in one sorted listing, so two
# runs of the switch can be compared line for line.
for unit in NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service \
	iwd.service iwd-wait-online.service iwd-alone-way-back.timer; do
	printf 'unit %s %s\n' "$unit" "$(systemctl is-enabled "$unit" 2>&1)"
done
find /etc/systemd/system /run/systemd/system -maxdepth 3 \( -type l -o -type f \) -printf '%p %l %s\n' |
	grep -v 'zz-fixture' | sort
printf 'main.conf %s\n' "$(sha256sum /etc/iwd/main.conf 2>/dev/null | cut -d' ' -f1 || echo absent)"
printf 'resolv.conf is link %s\n' "$([ -L /etc/resolv.conf ] && echo yes || echo no)"
find /var/lib/iwd -maxdepth 1 -name '*.psk' -printf 'iwd-file mode=%m owner=%u size=%s\n' 2>/dev/null | sort
printf 'boots-judged %s\n' "$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)"
printf 'reverted %s\n' "$(cat /var/lib/iwd-alone/reverted 2>/dev/null || echo absent)"
printf 'progress %s\n' "$([ -e /var/lib/iwd-alone/way-back-in-progress ] && echo present || echo absent)"
