#!/bin/sh
# The container arrangements that decide whether the four controls can mount a procfs of their own on this machine's
# kernel, each a container of the gate's own bounds with one option changed.
#
# Run as root on a machine that has the gate's container engine (probe.sh of this folder installs it) and the engine's
# own seccomp profile at /usr/share/containers/seccomp.json.
#
# The arms a reader needs:
#   K1 the gate's own arrangement as the code starts it: apparmor=unconfined, no capability added.
#   K2 K1 plus the capability Ubuntu's user-namespace restriction asks for.
#   K3 K2 plus `unmask=ALL`, which is the record's way 1 with the one option its measurement needs.
#   K4 K3 plus the engine's seccomp profile as a file, which is the gate's own profile without the two mount calls the
#      gate's module adds (those two are not asked by any arm here).
set -u
exec 2>&1

BOUNDS='--init --network=none --memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10'

run_arm() {
  name="$1"
  shift
  echo
  echo "################ $name"
  # shellcheck disable=SC2086
  podman run --rm $BOUNDS "$@" --volume /home/ubuntu/arms2.sh:/home/ubuntu/arms2.sh:ro \
    docker.io/library/debian:stable-slim /bin/sh /home/ubuntu/arms2.sh "$name"
  echo "################ $name container exit=$?"
}

run_arm 'K1: gate bounds, apparmor=unconfined (as the code starts the suite container)' \
  --security-opt apparmor=unconfined

run_arm 'K2: K1 plus --cap-add=SYS_ADMIN' \
  --security-opt apparmor=unconfined \
  --cap-add=SYS_ADMIN

run_arm 'K3: K2 plus --security-opt unmask=ALL' \
  --security-opt apparmor=unconfined \
  --cap-add=SYS_ADMIN \
  --security-opt unmask=ALL

run_arm 'K4: K3 plus the engine own seccomp profile passed as a file' \
  --security-opt apparmor=unconfined \
  --cap-add=SYS_ADMIN \
  --security-opt unmask=ALL \
  --security-opt seccomp=/usr/share/containers/seccomp.json
