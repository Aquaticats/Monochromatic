#!/bin/sh
# /root/cells/c3-switch-fails-from-a-state.sh
# What a failing step of the switch's list leaves, started from a state where iwd already carries the
# machine.  This cell is the third gate read of 2026-11-30's blocking finding as a run, and it runs twice
# over: the list this revision replaces, and the list this revision prints.
#
# Two words: the state the cell builds (c, or i for the state after the second moment), and which list
# runs (before, or new).
#
# The failing step is the same in every arm: `/etc/iwd` is made a regular file, so step 10's
# `install -D -m 0644 /root/iwd-alone/main.conf /etc/iwd/main.conf` cannot write into a folder and fails.
set -eu

state=$1
list=$2

design=/root/iwd-alone
files=/root/iwd-alone-files

echo "=== what this run is"
echo "state to build: $state"
echo "list that runs: $list"
echo "nmcli: $(command -v nmcli || echo none)"
nmcli --version 2>/dev/null || true

echo
echo "=== the state, built with the design's own files"
install -d -m 0755 "$design"
cp "$files"/* "$design"/
cp "$files"/the-switch-before-this-round "$design"/the-switch-before-this-round
case $list in
before) cp "$files"/the-switch-before-this-round "$design"/the-switch ;;
new) cp "$files"/the-switch "$design"/the-switch ;;
*)
	echo "the second word is the list, and it is 'before' or 'new'" >&2
	exit 2
	;;
esac
chmod 0755 "$design"/the-switch "$design"/the-switch-before-this-round \
	"$design"/move-secret "$design"/wait-online "$design"/way-back "$design"/the-libnm-stand-in

install -D -m 0755 "$design"/move-secret /usr/local/lib/iwd-alone/move-secret
install -D -m 0755 "$design"/wait-online /usr/local/lib/iwd-alone/wait-online
install -D -m 0755 "$design"/way-back /usr/local/lib/iwd-alone/way-back
install -D -m 0644 "$design"/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
install -D -m 0644 "$design"/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 "$design"/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload
# podman bind-mounts /etc/resolv.conf, so step 2's link cannot replace it until the mount is gone.  That is
# a property of the container and not of the machine, and every cell here removes it first.
if ! ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf 2>/dev/null; then
	umount /etc/resolv.conf 2>/dev/null || true
	rm -f /etc/resolv.conf
	ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf
fi
install -d -m 0700 /var/lib/iwd-alone
install -D -m 0644 "$design"/main.conf /etc/iwd/main.conf
install -d -m 0700 /var/lib/iwd
printf '[Security]\nPassphrase=made-up-passphrase\n' >/var/lib/iwd/EXAMPLE.psk
chown root:root /var/lib/iwd/EXAMPLE.psk
chmod 0600 /var/lib/iwd/EXAMPLE.psk

systemctl mask NetworkManager.service NetworkManager-wait-online.service \
	NetworkManager-dispatcher.service
systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer
# State C is the state after the switch's own boot, and the reboot ends the runtime mask step 8 leaves.
systemctl unmask --runtime iwd.service 2>/dev/null || true

if [ "$state" = i ]; then
	install -d -m 0755 /var/cache/iwd-alone-way-back
	file=$(ls /var/cache/pacman/pkg/networkmanager-*.pkg.tar.zst 2>/dev/null | head --lines=1)
	[ -n "$file" ] && install -m 0644 "$file" /var/cache/iwd-alone-way-back/
	pacman --remove --noconfirm networkmanager wpa_supplicant >/dev/null
fi

echo
echo "=== the real nmcli in this state, kept because the mover needs it and must not be given a stand-in"
set +e
nmcli --escape no --terse --fields TYPE,NAME connection show
echo "nmcli --fields TYPE,NAME connection show: rc=$?"
nmcli --escape no --get-values 802-11-wireless-security.psk-flags connection show x
echo "nmcli --get-values ... connection show: rc=$?"
set -e

echo
echo "=== the state before the list runs"
for unit in iwd.service iwd-wait-online.service iwd-alone-way-back.timer \
	NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service; do
	printf '%s %s\n' "$(systemctl is-enabled "$unit" 2>&1)" "$unit"
done
printf 'iwd network files: %s\n' "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' | wc --lines)"
printf 'copies: %s\n' "$(ls /var/cache/iwd-alone-way-back 2>/dev/null | wc --lines)"
printf '/etc/iwd is a folder: %s\n' "$([ -d /etc/iwd ] && echo yes || echo no)"

echo
echo "=== what the list's undo reads before any of it runs: NetworkManager's state and iwd's enablement link"
printf 'NetworkManager.service %s\n' "$(systemctl is-enabled NetworkManager.service 2>&1)"
printf 'iwd.service %s\n' "$(systemctl is-enabled iwd.service 2>&1)"
printf 'iwd enablement link: %s\n' \
	"$([ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] && echo present || echo absent)"
printf 'iwd runtime mask: %s\n' "$([ -L /run/systemd/system/iwd.service ] && echo present || echo absent)"

echo
echo "=== the step that is made to fail: /etc/iwd becomes a regular file"
rm -rf /etc/iwd
printf 'this is a regular file, so step 10 cannot write into /etc/iwd\n' >/etc/iwd
ls -l /etc/iwd

echo
echo "=== the list runs, from the state built above, and the step that fails is step 10"
set +e
sh "$design"/the-switch
rc=$?
set -e
echo "the list answered $rc"

echo
echo "=== the state it leaves"
for unit in iwd.service iwd-wait-online.service iwd-alone-way-back.timer \
	NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service; do
	printf '%s %s\n' "$(systemctl is-enabled "$unit" 2>&1)" "$unit"
done
printf 'iwd network files: %s\n' "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' | wc --lines)"
printf 'copies: %s\n' "$(ls /var/cache/iwd-alone-way-back 2>/dev/null | wc --lines)"
printf 'NetworkManager program: %s\n' "$(command -v NetworkManager || echo none)"
printf 'the guard is armed: %s\n' \
	"$([ "$(systemctl is-enabled iwd-alone-way-back.timer 2>&1)" = enabled ] && echo yes || echo no)"
# `is-enabled` answers `masked-runtime` for a unit whose enablement link is still there, and that link is
# what decides the next boot, so it is read on its own.
printf 'iwd is enabled for the next boot: %s\n' \
	"$([ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] && echo yes || echo no)"
printf 'iwd carries this machine into the next boot: %s\n' \
	"$([ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] &&
		[ "$(systemctl is-enabled NetworkManager.service 2>&1)" = masked ] && echo yes || echo no)"

echo
echo "=== the cause is mended and the same list runs once more, which is what a re-run from this state is"
rm -f /etc/iwd
install -d -m 0755 /etc/iwd
install -m 0644 "$design"/main.conf /etc/iwd/main.conf
set +e
sh "$design"/the-switch
again_rc=$?
set -e
echo "the list answered $again_rc with nothing made to fail"
printf 'iwd is enabled for the next boot: %s\n' \
	"$([ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] && echo yes || echo no)"
printf 'the guard is armed: %s\n' \
	"$([ "$(systemctl is-enabled iwd-alone-way-back.timer 2>&1)" = enabled ] && echo yes || echo no)"
