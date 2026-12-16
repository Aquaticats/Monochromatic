#!/bin/sh
# the-first-rehearsal.sh, run by the session that owns the design page, from the top of this checkout:
#
#   sh doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-first-rehearsal-run-in-a-container/the-first-rehearsal.sh
#
# It is the whole first rehearsal of
# `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md`:
# one container of this repository's base image with a real systemd,
# two network namespaces in it,
# two simulated radios from `mac80211_hwsim`,
# iwd as an access point in one namespace and as a station in the other,
# the checks the page lists,
# and the radios' removal.
#
# The two commands that need root on this machine are the session's own and are NOT run here:
#
#   sudo modprobe mac80211_hwsim radios=0     # before; this machine gains a device named hwsim0
#   sudo rmmod mac80211_hwsim                 # after; the module and the device go
#
# This script refuses to start until the module is loaded, and it prints the second command when it ends.
# It has never been run: the round that wrote it may not load a module on this machine.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
image=docker.io/cachyos/cachyos-v4:latest
name=first-rehearsal-$$-$(date +%s)

say() {
	printf '%s\n' "$*"
}

fail() {
	printf '%s\n' "$*" >&2
	exit 1
}

# 1. The preflight, which is about the host and not about the container.
if [ ! -e /sys/module/mac80211_hwsim ]; then
	fail "mac80211_hwsim is not loaded, and this script does not load it:
  sudo modprobe mac80211_hwsim radios=0
Then run this script again."
fi
say "mac80211_hwsim is loaded"
if [ -e /sys/class/net/hwsim0 ]; then
	say "this machine's own interface list holds hwsim0, which the module load added:"
	ip -brief link show hwsim0 || true
else
	say "no hwsim0 in /sys/class/net, which the page says the module load adds; that is recorded, not refused"
fi

# 2. The container, and its limits, which are the ones this repository's rules ask for.
cleanup() {
	podman rm --force "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

say "starting $image with a real systemd"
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

# 3. The packages, at this machine's versions, and the rehearsal's own script inside the container.
podman cp "$here/the-rehearsal-inside-the-container.sh" "$name":/root/rehearsal.sh
podman exec "$name" sed --in-place \
	's|^Server = https://cdn77.cachyos.org/repo/\$arch_v4/\$repo|Server = https://us.cachyos.org/repo/$arch_v4/$repo|' \
	/etc/pacman.d/cachyos-v4-mirrorlist
podman exec "$name" pacman --sync --refresh --noconfirm >/dev/null
# `iproute2` for the namespaces and the addresses, `iwd` for the daemon and its access-point mode,
# `dnsmasq` for the router's advertisements, and `systemd` for the resolver the page's handoff needs.
podman exec "$name" pacman --sync --noconfirm --needed \
	iproute2 iwd dnsmasq systemd >/dev/null
podman exec "$name" pacman --query iwd ell dnsmasq systemd

# 4. The rehearsal itself, and its own output, kept whole beside this script.
log=$here/the-run.txt
{
	say "the first rehearsal"
	say "run at $(date --iso-8601=seconds)"
	say "container: $image, --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10, a real systemd"
	say "the module was loaded by the session, and this script did not load it"
	say
	podman exec "$name" sh /root/rehearsal.sh 2>&1 || say "the rehearsal inside the container answered non-zero"
	say
	say "the rehearsal's own checks ended here; the host's own state is printed next"
} | tee "$log"

# 5. What the host holds now, and the command that ends it.
say
say "this machine's own interface list:"
ip --brief link show | sed --quiet '/hwsim/p' || say "  no hwsim device, which the page does not expect"
say
say "the rehearsal is over; the session's own second command ends what it added:"
say "  sudo rmmod mac80211_hwsim"
