#!/bin/sh
# /root/cells/c5-switch-arms.sh
# The switch's list, run in its final text from the states the page names as its starts, and with one step
# made to fail.  One word says which arm:
#
#   untouched   state A: the list runs twice, and the state after each run is compared line for line
#   a-fails     state A with step 9 made to fail (the passphrase), so the list's own undo is what runs
#   guard-state state E, the state the guard leaves: the fifth draft's step 10 runs first as the control,
#               and the corrected step 10 after it over the same corrected file
#   c-fails     state C, a machine iwd carries, with step 10 made to fail: nothing may be disabled
#
# The state is built with the design's own files where the design installs them, and the stand-in `nmcli` of
# the-fixtures is put in /usr/local/bin because the container has no card to read a Wi-Fi connection from.
set -eu

arm=$1

design=/root/iwd-alone
files=/root/iwd-alone-files
state_out=/root/cells/state.sh

reset_to_the_untouched_machine() {
	sh /root/cells/00-reset.sh >/dev/null
	rm -rf /etc/iwd
	rm -rf /var/lib/iwd
	install -d -m 0700 /var/lib/iwd
	rm -rf /var/cache/iwd-alone-way-back
}

install_the_designs_files() {
	install -d -m 0755 "$design"
	cp "$files"/* "$design"/
}

# State B, as the guard leaves it in E, is not what this builds: E is built by hand below, out of the state a
# first boot that failed on /etc/iwd/main.conf leaves behind.
build_state_e() {
	install_the_designs_files
	install -D -m 0755 "$design"/way-back /usr/local/lib/iwd-alone/way-back
	install -D -m 0755 "$design"/wait-online /usr/local/lib/iwd-alone/wait-online
	install -D -m 0755 "$design"/move-secret /usr/local/lib/iwd-alone/move-secret
	install -D -m 0644 "$design"/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
	install -D -m 0644 "$design"/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
	install -D -m 0644 "$design"/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
	systemctl daemon-reload
	# The first boot's own configuration, which is the file that failed: the page's first-boot text, left on
	# the machine by a boot whose guard fired, with `AddressRandomization=disabled` and nothing else of the
	# per-network file in it.
	install -d -m 0755 /etc/iwd
	install -m 0644 "$design"/main.conf /etc/iwd/main.conf
	# The network file the mover wrote on that first run, and the record it wrote beside it.
	install -d -m 0700 /var/lib/iwd
	printf '[Security]\nPassphrase=made-up-passphrase\n' >/var/lib/iwd/probe-network.psk
	chmod 0600 /var/lib/iwd/probe-network.psk
	install -d -m 0700 /var/lib/iwd-alone
	printf '%s\n' /var/lib/iwd/probe-network.psk >/var/lib/iwd-alone/moved-file
	chmod 0600 /var/lib/iwd-alone/moved-file
	printf 'reverted 2026-01-01T00:00:00+00:00; probe-network has no IPv4 default route after 90 s\n' \
		>/var/lib/iwd-alone/reverted
	printf '0\n' >/var/lib/iwd-alone/boots-judged
	# What the guard does when it fires: iwd out, NetworkManager in, this guard's timer disarmed.
	if [ -e /etc/systemd/system/multi-user.target.wants/iwd.service ]; then
		rm -f /etc/systemd/system/multi-user.target.wants/iwd.service
	fi
	systemctl mask iwd.service
	systemctl disable iwd-wait-online.service 2>/dev/null || true
	systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service 2>/dev/null || true
	systemctl enable NetworkManager.service NetworkManager-wait-online.service >/dev/null 2>&1 || true
	systemctl start --no-block NetworkManager.service 2>/dev/null || true
	systemctl daemon-reload
}

fingerprint() {
	{
		for unit in iwd.service iwd-wait-online.service iwd-alone-way-back.timer \
			NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service; do
			printf '%s %s\n' "$(systemctl is-enabled "$unit" 2>&1)" "$unit"
		done
		find /etc/systemd/system /run/systemd/system -mindepth 1 -maxdepth 3 \
			-name 'iwd*' -o -mindepth 1 -maxdepth 3 -name 'NetworkManager*' | sort
		printf 'enablement link iwd: %s\n' \
			"$([ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] && echo present || echo absent)"
		printf 'main.conf: %s bytes, AddressRandomization=%s\n' \
			"$([ -e /etc/iwd/main.conf ] && wc --bytes </etc/iwd/main.conf || echo absent)" \
			"$(sed -n 's/^AddressRandomization=//p' /etc/iwd/main.conf 2>/dev/null || echo absent)"
		printf 'iwd network files: %s\n' "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' | wc --lines)"
		printf 'boots-judged: %s\n' "$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)"
	} | sort
}

show_state() {
	sh "$state_out"
}

echo "=== what this run is"
echo "arm: $arm"
echo "nmcli: $(command -v nmcli || echo none)"
if [ -e "$design"/the-switch ]; then
	echo "the list that runs: $(wc --bytes <"$design"/the-switch) bytes of $design/the-switch, copied from"
	echo "the-designs-files/the-switch, which is the page's own block, byte for byte"
fi

case $arm in
untouched)
	reset_to_the_untouched_machine
	install_the_designs_files
	echo
	echo "=== the state before the list: A"
	show_state
	echo
	echo "=== the list, first run, from A"
	set +e
	sh "$design"/the-switch
	rc=$?
	set -e
	echo "the list answered $rc"
	echo
	echo "=== the state after the list: B"
	show_state
	fingerprint >/root/cells/fingerprint-of-B-one.txt
	echo
	echo "=== the list, second run, from B"
	set +e
	sh "$design"/the-switch
	again=$?
	set -e
	echo "the list answered $again"
	fingerprint >/root/cells/fingerprint-of-B-two.txt
	echo
	echo "=== the two fingerprints, and their difference"
	diff -u /root/cells/fingerprint-of-B-one.txt /root/cells/fingerprint-of-B-two.txt &&
		echo "no difference"
	echo
	echo "=== the last boots-record and the first boot's record, which the second run must not have lost"
	ls -l /var/lib/iwd-alone
	;;
a-fails)
	reset_to_the_untouched_machine
	install_the_designs_files
	echo
	echo "=== the state before the list: A"
	show_state
	echo
	echo "=== the step made to fail: /var/lib/iwd becomes a regular file, so step 9's mover cannot write"
	rm -rf /var/lib/iwd
	printf 'a regular file where iwd state folder belongs\n' >/var/lib/iwd
	ls -ld /var/lib/iwd
	echo
	echo "=== the list, from A, with step 9 failing"
	set +e
	sh "$design"/the-switch
	rc=$?
	set -e
	echo "the list answered $rc"
	echo
	echo "=== the state the undo leaves"
	show_state
	rm -f /var/lib/iwd
	;;
guard-state)
	# The control first, and then the mend, each from a machine built to the same state: E, the state the
	# guard leaves, with the configuration file the first boot failed on still in place.
	install_the_designs_files
	run_from_e() {
		description=$1
		list=$2
		echo
		echo "=== $description"
		reset_to_the_untouched_machine
		build_state_e
		# The owner's correction: the staged file gains a line the machine's file does not have, which is
		# what a correction to iwd's configuration looks like from the outside.
		printf '# the owner corrected this file after a first boot failed on it\n' >>"$design"/main.conf
		printf 'the staged file and the file on the machine are equal before the run: %s\n' \
			"$(cmp -s "$design"/main.conf /etc/iwd/main.conf && echo yes || echo no)"
		printf 'the staged file holds %s lines and the machine'"'"'s %s\n' \
			"$(wc --lines <"$design"/main.conf)" "$(wc --lines </etc/iwd/main.conf)"
		echo "--- step 10 of the list that runs:"
		sed -n '/^# 10\./,/^fi$/p' "$list" | sed -e 's/^/    /'
		set +e
		sh "$list"
		rc=$?
		set -e
		echo "the list answered $rc"
		printf 'the corrected file is the one on the machine now: %s\n' \
			"$(cmp -s "$design"/main.conf /etc/iwd/main.conf && echo yes || echo no)"
		printf 'the line the correction added, read back from /etc/iwd/main.conf: %s\n' \
			"$(grep --count 'the owner corrected this file' /etc/iwd/main.conf || true) line(s)"
		echo "--- the state the run leaves"
		show_state
	}

	# The fifth draft's step 10, restored on top of the final list: its condition was
	# `[ -e /etc/iwd/main.conf ]`, which is the whole of what the read found, and the rest of the list is the
	# final text, so that the two runs differ in that one condition and in nothing else.
	cp "$design"/the-switch /root/cells/the-switch-with-the-fifth-drafts-step-10
	# The `\$` is a literal dollar sign in the pattern this sed matches, and not a variable.
	# shellcheck disable=SC2016
	sed --in-place \
		--expression 's|^if \[ "\$iwd_running" = active \] && \[ -e /etc/iwd/main.conf \]; then$|if [ -e /etc/iwd/main.conf ]; then|' \
		/root/cells/the-switch-with-the-fifth-drafts-step-10
	printf 'the control list differs from the final one in %s lines\n' \
		"$(diff "$design"/the-switch /root/cells/the-switch-with-the-fifth-drafts-step-10 | wc --lines)"

	run_from_e "the fifth draft's step 10, from E, with the owner's correction in the staged file" \
		/root/cells/the-switch-with-the-fifth-drafts-step-10
	run_from_e "the final step 10, from the same state and the same correction" "$design"/the-switch
	;;
c-fails)
	reset_to_the_untouched_machine
	install_the_designs_files
	install -D -m 0755 "$design"/way-back /usr/local/lib/iwd-alone/way-back
	install -D -m 0755 "$design"/wait-online /usr/local/lib/iwd-alone/wait-online
	install -D -m 0755 "$design"/move-secret /usr/local/lib/iwd-alone/move-secret
	install -D -m 0644 "$design"/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
	install -D -m 0644 "$design"/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
	install -D -m 0644 "$design"/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
	systemctl daemon-reload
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
	install -D -m 0644 "$design"/main.conf /etc/iwd/main.conf
	# State C: iwd carries the link, NetworkManager is masked and its daemon is not running, and the reboot
	# has taken step 8's runtime mask away.
	systemctl mask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service
	systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer
	systemctl unmask --runtime iwd.service 2>/dev/null || true
	systemctl daemon-reload
	echo
	echo "=== the state before the list: C"
	show_state
	echo
	echo "=== the step made to fail: /etc/iwd becomes a regular file"
	rm -rf /etc/iwd
	printf 'a regular file where the configuration folder belongs\n' >/etc/iwd
	echo
	echo "=== the list, from C, with step 10 failing"
	set +e
	sh "$design"/the-switch
	rc=$?
	set -e
	echo "the list answered $rc"
	echo
	echo "=== the state it leaves: the enablement link, the waiter and the timer are what they were"
	show_state
	rm -f /etc/iwd
	;;
*)
	echo "usage: sh c5-switch-arms.sh untouched|a-fails|guard-state|c-fails" >&2
	exit 2
	;;
esac
