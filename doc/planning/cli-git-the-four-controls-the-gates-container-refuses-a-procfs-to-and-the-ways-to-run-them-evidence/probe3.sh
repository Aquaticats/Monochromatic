#!/bin/sh
# Which layer refuses the user namespace the four controls make, in a container of the gate's own bounds.
#
# Run as root on a machine that has the gate's container engine (the probe.sh of this folder installs it) and the
# engine's own seccomp profile at /usr/share/containers/seccomp.json, which the gate's preparation copies there.
#
# Each arrangement changes one thing from the one above it, so the line that answers differently names the layer.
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

run_arm 'E: gate bounds, apparmor=unconfined, the engine own seccomp profile passed as a file' \
  --security-opt apparmor=unconfined \
  --security-opt seccomp=/usr/share/containers/seccomp.json

run_arm 'F: gate bounds, apparmor=unconfined, seccomp=unconfined' \
  --security-opt apparmor=unconfined \
  --security-opt seccomp=unconfined

run_arm 'G: gate bounds, no apparmor option, seccomp=unconfined' \
  --security-opt seccomp=unconfined

run_arm 'H: gate bounds, apparmor=unconfined, --cap-add=SYS_ADMIN' \
  --security-opt apparmor=unconfined \
  --cap-add=SYS_ADMIN

run_arm 'I: no bounds at all, apparmor=unconfined' \
  --security-opt apparmor=unconfined

run_arm 'J: gate bounds, apparmor=unconfined, --security-opt unmask=ALL' \
  --security-opt apparmor=unconfined \
  --security-opt unmask=ALL
