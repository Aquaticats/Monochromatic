#!/bin/sh
# arm-c3.sh, run on the host from this folder: the cells this revision added.
#
#   sh arm-c3.sh switch-c-fails-before   the list this revision replaces, from the state iwd carries
#   sh arm-c3.sh switch-c-fails          the list this revision prints, from the same state
#   sh arm-c3.sh switch-i-fails-before   the list this revision replaces, from the state after the second moment
#   sh arm-c3.sh switch-i-fails          the list this revision prints, from the same state
#   sh arm-c3.sh libnm-stand-in          the stand-in package for the two libraries, in a container of its own
#
# Each run starts a container of this repository's base image with a real systemd, copies the design's own
# files and one cell into it, and runs the cell as root inside it.  The whole of each run's output is kept
# under `the-runs/<the cell>.txt`, which the repository's ignore rules do not drop.
#
# Run it through a cgroup of its own, as this repository's rules ask:
#   systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
#     -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=1024 -p IOWeight=1 -p RuntimeMaxSec=1800 \
#     -- sh arm-c3.sh switch-c-fails
set -eu

here=$(cd "$(dirname "$0")" && pwd)
runs=$here/the-runs
image=docker.io/cachyos/cachyos-v4:latest
name=c3-$$-$(date +%s)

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
	podman exec "$name" sh /root/setup.sh
}

case ${1:-} in
switch-c-fails-before | switch-c-fails | switch-i-fails-before | switch-i-fails)
	case $1 in
	*-c-*) state=c ;;
	*) state=i ;;
	esac
	case $1 in
	*-before) list=before ;;
	*) list=new ;;
	esac
	log=$runs/c3-$1.txt
	start_container
	install_packages
	podman cp "$here/the-designs-files" "$name":/root/iwd-alone-files
	podman cp "$here/the-cells/c3-switch-fails-from-a-state.sh" "$name":/root/c3.sh
	{
		echo "cell c3-$1"
		echo "run at $(date --iso-8601=seconds)"
		echo "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
		echo "the design's files are the ones under the-designs-files/, copied in unchanged"
		echo
		podman exec "$name" sh /root/c3.sh "$state" "$list" 2>&1 || cell_status=$?
		echo
		echo "the cell ended with status ${cell_status:-0}"
	} | tee "$log"
	;;
libnm-stand-in)
	log=$runs/c3-libnm-stand-in.txt
	start_container
	install_packages
	podman cp "$here/the-designs-files" "$name":/root/iwd-alone-files
	podman cp "$here/the-cells/c3-libnm-stand-in.sh" "$name":/root/c3.sh
	{
		echo "cell c3-libnm-stand-in"
		echo "run at $(date --iso-8601=seconds)"
		echo "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
		echo "the stand-in's script is the one under the-designs-files/, copied in unchanged"
		echo
		podman exec "$name" sh /root/c3.sh 2>&1 || cell_status=$?
		echo
		echo "the cell ended with status ${cell_status:-0}"
	} | tee "$log"
	;;
*)
	echo "usage: sh arm-c3.sh switch-c-fails-before|switch-c-fails|switch-i-fails-before|switch-i-fails|libnm-stand-in" >&2
	exit 2
	;;
esac
