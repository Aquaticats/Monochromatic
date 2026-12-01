#!/bin/sh
# Host side of the container runs for the revision of the iwd-alone design, 2026-11-30.
# Sourced by each arm.  Every podman call goes through a systemd-run scope of its own, as the brief asks.
set -eu

C=${C:-iwd-alone-revision}
S=/home/user/temp/agent/planning-the-move-to-iwd-alone-is-revised-against-its-second-gate-read-so-no-order-of-its-steps-leaves-the-machine-without-a-network-scratch
INC=$S/design-files
FIX=$S/fixtures
LOGS=$S/logs

scope() {
	systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
		--property=MemoryMax=3G --property=CPUQuota=200% --property=TasksMax=512 \
		--property=IOWeight=1 --property=RuntimeMaxSec=1800 --quiet -- "$@"
}

cexec() { scope podman exec "$C" "$@"; }
ccp() { scope podman cp "$1" "$C:$2"; }

# Run one cell's script, which is in $S/cells, and keep everything it printed.
cell() {
	name=$1
	file=$2
	bound=${3:-240}
	ccp "$S/cells/$file" /root/cells/"$name.sh"
	echo "===== $name ====="
	scope podman exec "$C" timeout "$bound" sh /root/cells/"$name.sh" 2>&1 | tee "$LOGS/$name.log"
	echo "===== $name ended ====="
}

wait_ready() {
	scope podman exec "$C" sh -c '
		for i in $(seq 90); do
			if systemctl is-system-running 2>/dev/null | grep -qE "running|degraded"; then
				exit 0
			fi
			sleep 1
		done
		exit 1
	'
}

# The next boot: the fixture says what the wireless device carries, and the container's own systemd boots
# with it, which is the only way /run is emptied and the timer is fired as the machine fires it.
boot() {
	carrier=$1
	route=$2
	ethernet=${3:-up}
	printf '%s\n' "$carrier" >"$FIX/carrier"
	printf '%s\n' "$route" >"$FIX/route"
	printf '%s\n' "$ethernet" >"$FIX/ethernet"
	ccp "$FIX/carrier" /etc/iwd-alone-fixtures/carrier
	ccp "$FIX/route" /etc/iwd-alone-fixtures/route
	ccp "$FIX/ethernet" /etc/iwd-alone-fixtures/ethernet
	scope podman restart --time 10 "$C" >/dev/null
	wait_ready
}

start_container() {
	# The detaching container keeps its conmon inside this scope, so the scope is what keeps it alive: this
	# one carries a bound of six hours rather than an arm's minutes, and the container is removed when the
	# runs end.
	systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
		--property=MemoryMax=4G --property=CPUQuota=200% --property=TasksMax=512 \
		--property=IOWeight=1 --property=RuntimeMaxSec=21600 \
		podman run --detach --name "$C" --user=0 --cpus=2 --memory=3g --pids-limit=1024 \
		--blkio-weight=10 --systemd=always --security-opt=label=disable \
		--cap-add=NET_ADMIN --cap-add=SYS_ADMIN \
		--mount=type=bind,source="$FIX/machine-id",destination=/etc/machine-id,readonly \
		--rm --entrypoint=/usr/lib/systemd/systemd docker.io/cachyos/cachyos-v4:latest >/dev/null
	wait_ready
}

# Everything the design's own lists read, in the places they read it, plus the two fixtures.
stage() {
	cexec install -d -m 0755 /root/iwd-alone /usr/local/lib/iwd-alone /root/cells \
		/usr/local/lib/iwd-alone-fixtures /etc/iwd-alone-fixtures
	for f in move-secret wait-online way-back iwd-wait-online.service iwd-alone-way-back.service \
		iwd-alone-way-back.timer main.conf main.conf.by-network the-copies the-second-moment \
		the-hand-undo the-switch; do
		ccp "$INC/$f" /root/iwd-alone/"$f"
	done
	ccp "$FIX/stand-in-nmcli" /usr/local/bin/nmcli
	ccp "$FIX/wireless-device" /usr/local/lib/iwd-alone-fixtures/wireless-device
	ccp "$FIX/fixture-wireless-device.service" /etc/systemd/system/zz-fixture-wireless-device.service
	ccp "$FIX/carrier" /etc/iwd-alone-fixtures/carrier
	ccp "$FIX/route" /etc/iwd-alone-fixtures/route
	ccp "$FIX/ethernet" /etc/iwd-alone-fixtures/ethernet
	cexec sh -c 'chmod 0755 /usr/local/bin/nmcli /usr/local/lib/iwd-alone-fixtures/wireless-device /root/iwd-alone/move-secret /root/iwd-alone/wait-online /root/iwd-alone/way-back /root/iwd-alone/the-switch /root/iwd-alone/the-copies /root/iwd-alone/the-second-moment /root/iwd-alone/the-hand-undo'
	cexec systemctl enable zz-fixture-wireless-device.service
}

stop_container() {
	scope podman rm --force "$C" >/dev/null 2>&1 || true
}
