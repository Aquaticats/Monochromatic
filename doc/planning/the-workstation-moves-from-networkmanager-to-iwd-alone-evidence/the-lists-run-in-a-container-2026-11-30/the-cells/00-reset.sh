#!/bin/sh
# podman bind-mounts /etc/resolv.conf, so the switch's link step cannot replace it; this puts a plain file
# with the nameservers that answer at this moment there.
if [ -s /etc/resolv.conf ]; then
	cat /etc/resolv.conf >/run/resolv.conf.for-the-container
	umount /etc/resolv.conf 2>/dev/null || true
	rm -f /etc/resolv.conf
	cp /run/resolv.conf.for-the-container /etc/resolv.conf
	install -d -m 0755 /run/systemd/resolve
	cp /run/resolv.conf.for-the-container /run/systemd/resolve/stub-resolv.conf
fi
# Back to the state a machine is in before this design has touched it: NetworkManager is the daemon, and
# nothing of the design is installed, enabled or written.
# A run that was killed inside a `pacman` transaction leaves its lock; nothing in a container needs it.
rm -f /var/lib/pacman/db.lck
systemctl stop iwd-alone-way-back.timer 2>/dev/null || true
systemctl disable iwd-alone-way-back.timer 2>/dev/null || true
systemctl stop iwd.service 2>/dev/null || true
systemctl disable iwd.service 2>/dev/null || true
systemctl disable iwd-wait-online.service 2>/dev/null || true
systemctl unmask --runtime iwd.service 2>/dev/null || true
systemctl unmask iwd.service 2>/dev/null || true
systemctl unmask --runtime NetworkManager.service 2>/dev/null || true
systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
	NetworkManager-dispatcher.service 2>/dev/null || true
systemctl enable NetworkManager.service NetworkManager-wait-online.service 2>/dev/null || true
systemctl start --no-block NetworkManager.service 2>/dev/null || true
rm -f /etc/systemd/system/iwd-wait-online.service
rm -f /etc/systemd/system/iwd-alone-way-back.service
rm -f /etc/systemd/system/iwd-alone-way-back.timer
rm -f /usr/local/lib/iwd-alone/move-secret
rm -f /usr/local/lib/iwd-alone/wait-online
rm -f /usr/local/lib/iwd-alone/way-back
rm -f /etc/iwd/main.conf
rm -f /var/lib/iwd/probe-network.psk
rm -f /var/lib/iwd/.move-secret.tmp
rm -rf /var/lib/iwd-alone
rm -rf /var/cache/iwd-alone-way-back
systemctl daemon-reload
echo "reset done"
sh /root/cells/state.sh
