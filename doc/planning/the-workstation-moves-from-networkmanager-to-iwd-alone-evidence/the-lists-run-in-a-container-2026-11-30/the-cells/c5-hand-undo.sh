#!/bin/sh
# /root/cells/c5-hand-undo.sh
# The hand undo in its final text, from the state the switch's own boot leaves: the way back with --force runs
# first, and then the files go.  What this cell is for, besides the list working, is the network file: the
# fifth gate read found the list removing every `*.psk` in /var/lib/iwd, which is iwd's file for every network
# the owner joined and not only the one this design wrote.
set -eu

design=/root/iwd-alone
files=/root/iwd-alone-files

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
install -D -m 0644 "$design"/iwd-alone-copies.path /etc/systemd/system/iwd-alone-copies.path
install -D -m 0644 "$design"/iwd-alone-copies.service /etc/systemd/system/iwd-alone-copies.service
install -D -m 0644 "$design"/iwd-alone-copies.hook /etc/pacman.d/hooks/iwd-alone-copies.hook
systemctl daemon-reload
if ! ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf 2>/dev/null; then
	umount /etc/resolv.conf 2>/dev/null || true
	rm -f /etc/resolv.conf
	ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf
fi
# Two iwd network files: the one this design's mover wrote, and one for a network the owner joined later with
# `iwctl`.  The second is the file the earlier list deleted.
install -d -m 0700 /var/lib/iwd
printf '[Security]\nPassphrase=made-up-passphrase\n' >/var/lib/iwd/probe-network.psk
printf '[Security]\nPassphrase=another-made-up-passphrase\n' >/var/lib/iwd/another-network.psk
chmod 0600 /var/lib/iwd/probe-network.psk /var/lib/iwd/another-network.psk
install -d -m 0700 /var/lib/iwd-alone
printf '%s\n' /var/lib/iwd/probe-network.psk >/var/lib/iwd-alone/moved-file
chmod 0600 /var/lib/iwd-alone/moved-file
install -D -m 0644 "$design"/main.conf /etc/iwd/main.conf
install -d -m 0755 /var/cache/iwd-alone-way-back
# A copy of the same list, so that a second run of it after the first can be shown: the first run leaves the
# way back's script gone, which is what the second run's first step reads.
cp "$design"/the-hand-undo /root/the-hand-undo-again
install -m 0644 "$design"/the-set /var/cache/iwd-alone-way-back/the-set 2>/dev/null || true
systemctl mask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service
systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer
systemctl unmask --runtime iwd.service 2>/dev/null || true
systemctl daemon-reload

echo "=== the state before the hand undo: C"
sh /root/cells/state.sh
printf 'iwd network files, by name: %s\n' "$(find /var/lib/iwd -maxdepth 1 -mindepth 1 -printf '%f\n' | tr '\n' ' ')"

echo
echo "=== the hand undo, in its final text"
set +e
sh "$design"/the-hand-undo
rc=$?
set -e
echo "the hand undo answered $rc"

echo
echo "=== the state it leaves"
sh /root/cells/state.sh
printf 'iwd network files that are still there, by name: %s\n' "$(find /var/lib/iwd -maxdepth 1 -mindepth 1 -printf '%f\n' | tr '\n' ' ')"
printf 'the record of the file the design wrote: %s\n' \
	"$([ -e /var/lib/iwd-alone/moved-file ] && echo present || echo gone)"
printf 'this design'"'"'s own files:\n'
for file in /etc/iwd/main.conf /etc/systemd/system/iwd-wait-online.service \
	/etc/systemd/system/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.timer \
	/usr/local/lib/iwd-alone/way-back /usr/local/lib/iwd-alone/move-secret \
	/usr/local/lib/iwd-alone/wait-online /var/cache/iwd-alone-way-back; do
	printf '  %s %s\n' "$([ -e "$file" ] && echo present || echo gone)" "$file"
done

echo
echo "=== the same list a second time, which finds its own script gone"
set +e
sh /root/the-hand-undo-again
again=$?
set -e
echo "the second run answered $again"
printf 'NetworkManager is enabled: %s\n' "$(systemctl is-enabled NetworkManager.service 2>&1)"
