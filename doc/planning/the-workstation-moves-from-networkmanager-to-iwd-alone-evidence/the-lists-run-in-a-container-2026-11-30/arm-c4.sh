#!/bin/sh
# arm-c4.sh, run on the host from this folder: the two cells this round added.
#
#   sh arm-c4.sh way-back-beside-the-stand-in   the way back's transaction beside the stand-in, control first
#   sh arm-c4.sh copies-kept-fresh              the hook, the path unit, the refresh and the dry run
#   sh arm-c4.sh first-boot-record               the guard's first-boot record, which the gate read found
#                                                written on the wrong boot
#
# Each run starts a container of this repository's base image with a real systemd, copies in the design's own
# files and one cell, and runs the cell as root inside it.  The whole output of each run is kept under
# `the-runs/<the cell>.txt`, which this repository's ignore rules do not drop.
#
# Run it through a cgroup of its own, as this repository's rules ask:
#   systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
#     -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=1024 -p IOWeight=1 -p RuntimeMaxSec=2700 \
#     -- sh arm-c4.sh copies-kept-fresh
set -eu

here=$(cd "$(dirname "$0")" && pwd)
runs=$here/the-runs
files=$here/the-designs-files
image=docker.io/cachyos/cachyos-v4:latest
name=c4-$$-$(date +%s)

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
	podman cp "$here/the-cells/c3-container-setup.sh" "$name":/root/setup.sh
	# pacman runs a hook in a fresh network namespace and aborts it when that namespace cannot be made.  This
	# container is unprivileged, so the namespace is not always there, and pacman.conf(5)'s
	# DisableSandboxNetwork is the option for exactly that.  It is a property of the container and not of the
	# design: on this machine a hook runs in that namespace with only a loopback interface.
	podman exec "$name" sh -c 'sed --in-place "0,/^\[options\]\$/s//[options]\nDisableSandboxNetwork/" /etc/pacman.conf; grep --line-number DisableSandboxNetwork /etc/pacman.conf'
}

case ${1:-} in
way-back-beside-the-stand-in)
	log=$runs/c4-way-back-beside-the-stand-in.txt
	start_container
	install_packages
	podman cp "$files" "$name":/root/design-files
	podman cp "$here/the-cells/c4-way-back-beside-the-stand-in.sh" "$name":/root/c4.sh
	{
		echo "cell c4-way-back-beside-the-stand-in"
		echo "run at $(date --iso-8601=seconds)"
		echo "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
		echo "the design's files are the ones under the-designs-files/, copied in unchanged; the control is"
		echo "the way-back-before-this-round beside them, which is what the page printed before this round"
		echo
		echo "=== the container's package set-up, which is part of the record of the versions that ran"
		podman exec "$name" sh /root/setup.sh 2>&1
		echo
		podman exec "$name" sh /root/c4.sh /root/design-files/way-back-before-this-round \
			/root/design-files 2>&1 || cell_status=$?
		echo
		echo "the cell ended with status ${cell_status:-0}"
	} | tee "$log"
	;;
copies-kept-fresh)
	log=$runs/c4-copies-kept-fresh.txt
	start_container
	install_packages
	podman cp "$files" "$name":/root/design-files
	podman cp "$here/the-cells/c4-copies-kept-fresh.sh" "$name":/root/c4.sh
	{
		echo "cell c4-copies-kept-fresh"
		echo "run at $(date --iso-8601=seconds)"
		echo "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
		echo "the hook, the two units and the two programs are the ones under the-designs-files/, copied in"
		echo "unchanged; the copy step is the design's own"
		echo
		echo "=== the container's package set-up, which is part of the record of the versions that ran"
		podman exec "$name" sh /root/setup.sh 2>&1
		echo
		podman exec "$name" sh /root/c4.sh /root/design-files 2>&1 || cell_status=$?
		echo
		echo "the cell ended with status ${cell_status:-0}"
	} | tee "$log"
	;;
first-boot-record)
	log=$runs/c4-first-boot-record.txt
	start_container
	install_packages
	podman cp "$files" "$name":/root/design-files
	podman cp "$here/the-fixtures" "$name":/root/fixtures
	podman exec "$name" install -d -m 0755 /root/cells
	podman cp "$here/the-cells/00-reset.sh" "$name":/root/cells/00-reset.sh
	podman cp "$here/the-cells/c4-first-boot-record.sh" "$name":/root/c4.sh
	{
		echo "cell c4-first-boot-record"
		echo "run at $(date --iso-8601=seconds)"
		echo "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
		echo "the way back is the one under the-designs-files/, copied in unchanged; the device and the carrier"
		echo "are the fixtures the other cells use"
		echo
		echo "=== the container's package set-up, which is part of the record of the versions that ran"
		podman exec "$name" sh /root/setup.sh 2>&1
		echo
		podman exec "$name" sh -c '
			install -d -m 0755 /root/cells /usr/local/lib/iwd-alone-fixtures /root/iwd-alone
			cp /root/design-files/* /root/iwd-alone/
			chmod 0755 /root/iwd-alone/way-back /root/iwd-alone/move-secret /root/iwd-alone/wait-online
			cp /root/fixtures/wireless-device /usr/local/lib/iwd-alone-fixtures/wireless-device
			chmod 0755 /usr/local/lib/iwd-alone-fixtures/wireless-device
			install -D -m 0755 /root/iwd-alone/way-back /usr/local/lib/iwd-alone/way-back
			sh /root/c4.sh' 2>&1 || cell_status=$?
		echo
		echo "the cell ended with status ${cell_status:-0}"
	} | tee "$log"
	;;
*)
	echo "usage: sh arm-c4.sh way-back-beside-the-stand-in|copies-kept-fresh|first-boot-record" >&2
	exit 2
	;;
esac
