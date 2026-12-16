#!/bin/sh
# arm-c5.sh, run on the host from this folder: the cells this round, the fifth, added.
#
#   sh arm-c5.sh second-moment          the second moment's own list, whole, and with its copy step failing
#   sh arm-c5.sh switch-untouched       the switch's list, final text, twice from the untouched machine
#   sh arm-c5.sh switch-a-fails         the switch's list with step 9 made to fail, so its undo runs
#   sh arm-c5.sh switch-guard-state     the fifth draft's step 10 and the final one, from the guard's state
#   sh arm-c5.sh switch-c-fails         the switch's list from a machine iwd carries, with a step failing
#   sh arm-c5.sh way-back-judge         the guard judging a boot with no route, and putting NetworkManager back
#   sh arm-c5.sh way-back-stale-lock    the packages-only run over a lock no pacman process holds
#   sh arm-c5.sh way-back-live-lock     the same over a lock a process named pacman holds
#   sh arm-c5.sh way-back-gone-folder   the same with the copies folder missing, as a killed refresh leaves it
#   sh arm-c5.sh refusal                a refusal that outlives its run, and reaches pacman's own output
#   sh arm-c5.sh hand-undo              the hand undo from the switched machine, twice
#   sh arm-c5.sh copies-swap            the two-rename gap, and the single rename that replaces it
#
# Each run starts a container of this repository's base image with a real systemd, copies the evidence folder's
# own files in, and runs one cell as root inside it.  The whole of each run's output is kept under
# `the-runs/<the cell>.txt`, which the repository's ignore rules do not drop.
#
# Run it through a cgroup of its own, as this repository's rules ask:
#   systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
#     -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=1024 -p IOWeight=1 -p RuntimeMaxSec=2700 \
#     -- sh arm-c5.sh switch-guard-state
set -eu

here=$(cd "$(dirname "$0")" && pwd)
runs=$here/the-runs
files=$here/the-designs-files
cells=$here/the-cells
fixtures=$here/the-fixtures
image=docker.io/cachyos/cachyos-v4:latest
name=c5-$$-$(date +%s)

install -d -m 0755 "$runs"

cell_status=0

stop_container() {
	podman rm --force "$name" >/dev/null 2>&1 || true
}
trap stop_container EXIT

start_container() {
	podman run --detach --rm --name "$name" --user=0 \
		--cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10 \
		--systemd=always --security-opt=label=disable --cap-add=NET_ADMIN --cap-add=SYS_ADMIN \
		--entrypoint=/usr/lib/systemd/systemd "$image" >/dev/null
	waited=0
	while [ "$waited" -lt 90 ]; do
		if podman exec "$name" systemctl is-system-running 2>/dev/null |
			grep --quiet --extended-regexp 'running|degraded'; then
			break
		fi
		sleep 1
		waited=$(( waited + 1 ))
	done
	podman exec "$name" systemctl is-system-running || true
}

install_packages() {
	podman cp "$cells/c3-container-setup.sh" "$name":/root/setup.sh
	# pacman runs a hook in a fresh network namespace and aborts the transaction when that namespace cannot be
	# made.  This container is unprivileged, so the namespace is not always there, and pacman.conf(5)'s
	# DisableSandboxNetwork is the option for exactly that.  It is a property of the container and not of the
	# design: on this machine a hook runs in that namespace with only a loopback interface.
	podman exec "$name" sh -c 'sed --in-place "0,/^\[options\]\$/s//[options]\nDisableSandboxNetwork/" /etc/pacman.conf; grep --line-number DisableSandboxNetwork /etc/pacman.conf'
}

install_the_container_s_fixtures() {
	# /root/cells is made by the copy itself: a destination that does not exist is created as a copy of the
	# folder that is given, and one that exists would hold the folder inside it instead of its files.
	podman exec "$name" install -d -m 0755 /usr/local/lib/iwd-alone-fixtures /root/iwd-alone /usr/local/bin
	podman cp "$cells" "$name":/root/cells
	podman cp "$fixtures" "$name":/root/fixtures
	podman cp "$files" "$name":/root/iwd-alone-files
	podman exec "$name" sh -c '
		chmod 0755 /root/cells/*.sh
		cp /root/fixtures/wireless-device /usr/local/lib/iwd-alone-fixtures/wireless-device
		chmod 0755 /usr/local/lib/iwd-alone-fixtures/wireless-device
		cp /root/fixtures/stand-in-nmcli /usr/local/bin/nmcli
		chmod 0755 /usr/local/bin/nmcli
		install -D -m 0644 /root/fixtures/fixture-wireless-device.service \
			/etc/systemd/system/fixture-wireless-device.service
		ln -sfn /etc/systemd/system/fixture-wireless-device.service \
			/etc/systemd/system/multi-user.target.wants/fixture-wireless-device.service
		install -d -m 0755 /etc/iwd-alone-fixtures
		cp /root/fixtures/carrier /root/fixtures/route /etc/iwd-alone-fixtures/
		systemctl daemon-reload
		systemctl start fixture-wireless-device.service || true
		ip -4 route show default; ip link show wlan0 | head --lines=2'
}

run_a_cell() {
	label=$1
	cell=$2
	shift 2
	log=$runs/"$label".txt
	{
		echo "cell $label"
		echo "run at $(date --iso-8601=seconds)"
		echo "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
		echo "the design's files are the ones under the-designs-files/, copied in unchanged; the device and the"
		echo "carrier are the fixtures the other cells use, and the stand-in nmcli is the-fixtures/stand-in-nmcli"
		echo
		echo "=== the container's package set-up, which is part of the record of the versions that ran"
		podman exec "$name" sh /root/setup.sh 2>&1
		echo
		podman exec "$name" sh /root/cells/"$cell".sh "$@" 2>&1 || cell_status=$?
		echo
		echo "the cell ended with status ${cell_status:-0}"
	} | tee "$log"
}

case ${1:-} in
second-moment) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-second-moment c5-second-moment ;;
switch-untouched) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-switch-untouched c5-switch-arms untouched ;;
switch-a-fails) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-switch-a-fails c5-switch-arms a-fails ;;
switch-guard-state) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-switch-guard-state c5-switch-arms guard-state ;;
switch-c-fails) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-switch-c-fails c5-switch-arms c-fails ;;
way-back-judge) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-way-back-judge c5-way-back-arms judge-no-route ;;
way-back-stale-lock) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-way-back-stale-lock c5-way-back-arms stale-lock ;;
way-back-live-lock) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-way-back-live-lock c5-way-back-arms live-lock ;;
way-back-gone-folder) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-way-back-gone-folder c5-way-back-arms gone-folder ;;
refusal) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-refusal-reaches-the-owner c5-refusal-reaches-the-owner ;;
hand-undo) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-hand-undo c5-hand-undo ;;
copies-swap) start_container; install_packages; install_the_container_s_fixtures
	run_a_cell c5-copies-swap c5-copies-swap ;;
*)
	echo "usage: sh arm-c5.sh second-moment|switch-untouched|switch-a-fails|switch-guard-state|" >&2
	echo "         switch-c-fails|" >&2
	echo "         way-back-judge|way-back-stale-lock|way-back-live-lock|way-back-gone-folder|" >&2
	echo "         refusal|hand-undo|copies-swap" >&2
	exit 2
	;;
esac
