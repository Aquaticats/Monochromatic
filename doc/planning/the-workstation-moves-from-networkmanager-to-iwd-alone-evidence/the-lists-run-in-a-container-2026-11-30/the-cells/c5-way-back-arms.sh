#!/bin/sh
# /root/cells/c5-way-back-arms.sh
# The way back's script in its final text, from the states the page names for it, with the four defects the
# fifth gate read named made to happen: a stale database lock, a copies folder missing because a refresh was
# killed beside it, a copies folder holding a file the transaction needs and a refusal file whose contents must
# outlive the run that wrote it.  One word says which arm:
#
#   judge-no-route  state D: iwd carries and brings no route, the packages are installed, and the boot's guard
#                   judges it, waits its bound, and puts NetworkManager back
#   stale-lock      state J: the packages are gone and the copies hold the set, and a database lock that no
#                   pacman process holds is there: the packages-only run must remove it and reinstall
#   live-lock       the same, with a process named pacman holding the lock: nothing may be removed, and the run
#                   answers 3 after its bound
#   gone-folder     the same as stale-lock, with the copies moved aside under the name an interrupted refresh
#                   of the fourth draft left them under, and no folder where the way back reads
#
# The lock a crash leaves is a file.  The lock a live pacman holds is the same file, and this cell makes the
# process with a copy of `/bin/sleep` named `pacman`, which is a fixture and is marked as one where it is made.
set -eu

arm=$1

design=/root/iwd-alone
files=/root/iwd-alone-files
copies=/var/cache/iwd-alone-way-back

reset_to_the_untouched_machine() {
	sh /root/cells/00-reset.sh >/dev/null
	rm -rf /etc/iwd
	rm -rf /var/cache/iwd-alone-way-back
}

install_the_way_back() {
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
	systemctl daemon-reload
}

make_the_copies() {
	sh "$design"/the-copies >/root/cells/the-copies.log 2>&1 || {
		echo "the copy step answered non-zero; its own output follows"
		cat /root/cells/the-copies.log
		return 1
	}
	tail --lines=3 /root/cells/the-copies.log
	printf 'the copies hold %s package files and %s\n' \
		"$(find "$copies" -name '*.pkg.tar.zst' | wc --lines)" "$(sed --expression='s/^/set: /' "$copies"/the-set | tr '\n' ' ')"
}

echo "=== what this run is"
echo "arm: $arm"
echo "the script that runs: $design/way-back, copied from the-designs-files/way-back"
echo "coreutils: $(mv --version | head --lines=1)"

case $arm in
judge-no-route)
	reset_to_the_untouched_machine
	install_the_way_back
	if ! ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf 2>/dev/null; then
		umount /etc/resolv.conf 2>/dev/null || true
		rm -f /etc/resolv.conf
		ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf
	fi
	install -d -m 0700 /var/lib/iwd
	printf '[Security]\nPassphrase=made-up-passphrase\n' >/var/lib/iwd/probe-network.psk
	chmod 0600 /var/lib/iwd/probe-network.psk
	install -d -m 0700 /var/lib/iwd-alone
	printf '%s\n' /var/lib/iwd/probe-network.psk >/var/lib/iwd-alone/moved-file
	# State D: iwd enabled for this boot, NetworkManager masked, and the container's fixture device with no
	# carrier and no route, which is what the guard judges.
	systemctl mask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service
	systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer
	systemctl daemon-reload
	# The carrier and the route the fixture device has are taken away: /etc/iwd-alone-fixtures/carrier is what
	# the fixture unit reads at a boot, and `fixture-route.sh` is what changes the running device.
	sh /root/cells/fixture-route.sh down || true
	echo
	echo "=== the state before the guard runs"
	sh /root/cells/state.sh
	printf 'iwd-alone-way-back.timer: %s / %s\n' \
		"$(systemctl is-enabled iwd-alone-way-back.timer 2>&1)" \
		"$(systemctl is-active iwd-alone-way-back.timer 2>&1)"
	echo
	echo "=== the guard runs, which is the same script with no word"
	set +e
	sh /usr/local/lib/iwd-alone/way-back
	rc=$?
	set -e
	echo "the guard answered $rc"
	echo
	echo "=== the journal of the unit that ran it, when it ran as a unit elsewhere; here it ran from this shell"
	echo "=== the state after the guard"
	sh /root/cells/state.sh
	echo
	echo "=== the files the guard wrote"
	ls -l /var/lib/iwd-alone
	cat /var/lib/iwd-alone/first-boot
	cat /var/lib/iwd-alone/reverted
	;;
stale-lock | live-lock | gone-folder)
	reset_to_the_untouched_machine
	install_the_way_back
	# State I first, so the copies are the set this machine's own copy step works out, and then the second
	# moment's removals, which leave networkmanager's packages gone and the set on disk.
	if ! make_the_copies; then exit 1; fi
	pacman --remove --noconfirm networkmanager wpa_supplicant >/root/cells/removal.log 2>&1 ||
		tail --lines=20 /root/cells/removal.log
	tail --lines=2 /root/cells/removal.log
	printf 'NetworkManager program after the removal: %s\n' "$(command -v NetworkManager || echo none)"
	echo
	case $arm in
	stale-lock)
		echo "=== the lock a crash or a power cut leaves: the file, and no pacman process"
		printf 'left by a container that was killed mid-transaction\n' >/var/lib/pacman/db.lck
		ls -l /var/lib/pacman/db.lck
		pgrep -x pacman || echo "pgrep -x pacman: no process"
		;;
	live-lock)
		echo "=== the lock a running pacman holds: the same file, and a process named pacman"
		printf 'held by a pacman that is still running\n' >/var/lib/pacman/db.lck
		# A fixture, and it is one: a copy of the container's own /bin/sleep, named pacman, so that
		# `pgrep -x pacman` finds a process with that name for as long as the copy sleeps.
		cp /bin/sleep /root/pacman
		/root/pacman 120 &
		sleep 1
		pgrep -a -x pacman
		;;
	gone-folder)
		echo "=== the copies folder missing, with the set where an interrupted refresh left it"
		mv "$copies" /var/cache/iwd-alone-way-back.gone
		ls -d /var/cache/iwd-alone-way-back.gone
		[ -e "$copies" ] && echo "the copies folder is still there, which this arm does not want" ||
			echo "the copies folder is gone, which is the state an interrupted refresh leaves"
		;;
	esac
	echo
	echo "=== the way back with --packages-only, which is the reinstall and nothing else"
	set +e
	sh /usr/local/lib/iwd-alone/way-back --packages-only
	rc=$?
	set -e
	echo "the way back answered $rc"
	echo
	echo "=== what the machine holds afterwards"
	printf 'NetworkManager program: %s\n' "$(command -v NetworkManager || echo none)"
	pacman --query networkmanager wpa_supplicant 2>&1 | sed --expression='s/^/  /'
	printf 'the copies folder holds %s package files\n' \
		"$(find "$copies" -name '*.pkg.tar.zst' 2>/dev/null | wc --lines)"
	printf 'the lock file: %s\n' "$([ -e /var/lib/pacman/db.lck ] && echo present || echo gone)"
	pgrep -a -x pacman || echo "pgrep -x pacman: no process"
	if [ "$arm" = live-lock ]; then
		kill %1 2>/dev/null || true
	fi
	;;
*)
	echo "usage: sh c5-way-back-arms.sh judge-no-route|stale-lock|live-lock|gone-folder" >&2
	exit 2
	;;
esac
