#!/bin/sh
# Does `--security-opt unmask=ALL` alone make the four controls' mount succeed, in the state the gate's preparation
# leaves a machine?
#
# Run as root on a machine whose preparation has run (the sysctl the shared preparation writes is printed first).
set -u
exec 2>&1

echo "apparmor_restrict_unprivileged_userns=$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"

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

run_arm 'K0: gate bounds, apparmor=unconfined, unmask=ALL, no capability added' \
  --security-opt apparmor=unconfined \
  --security-opt unmask=ALL

run_arm 'K5: K0 plus the engine own seccomp profile passed as a file' \
  --security-opt apparmor=unconfined \
  --security-opt unmask=ALL \
  --security-opt seccomp=/usr/share/containers/seccomp.json

run_arm 'K6: gate bounds, apparmor=unconfined, unmask=/proc/sys, unmask=/proc/sysrq-trigger only' \
  --security-opt apparmor=unconfined \
  --security-opt unmask=/proc/sys \
  --security-opt unmask=/proc/sysrq-trigger
