#!/bin/sh
# NetworkManager's unit is there and its daemon cannot start: the guard must put iwd back and mask
# NetworkManager again, so the next boot tries the same thing.
set -u
sh /root/cells/00-reset.sh
echo '=== the switch, complete'
sh /root/iwd-alone/the-switch
install -D -m 0644 /root/iwd-alone/nm-cannot-start.conf \
	/etc/systemd/system/NetworkManager.service.d/cannot-start.conf
systemctl daemon-reload
echo '=== NetworkManager stopped, as a boot finds it when its unit cannot start'
systemctl stop NetworkManager.service
systemctl is-active NetworkManager.service
echo '=== the guard, with no link and NetworkManager unable to start'
sh /root/iwd-alone/way-back
echo "rc=$?"
echo '=== the state: iwd enabled again, NetworkManager masked again, the count one higher'
sh /root/cells/state.sh
rm -f /etc/systemd/system/NetworkManager.service.d/cannot-start.conf
rmdir /etc/systemd/system/NetworkManager.service.d
systemctl daemon-reload
