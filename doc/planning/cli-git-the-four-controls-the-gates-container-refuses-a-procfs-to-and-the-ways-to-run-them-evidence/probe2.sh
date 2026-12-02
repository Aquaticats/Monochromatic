#!/bin/sh
# The layer-by-layer read of what refuses a user namespace of the process's own in this machine's containers.
#
# Run as root on a machine that already has the gate's container engine (the probe.sh of this folder installs it).
# Each container is one arrangement of the start options, and each prints arms2.sh's lines in order.
set -u
exec 2>&1

run_arm() {
  name="$1"
  shift
  echo
  echo "################ $name"
  podman run --rm "$@" --volume /home/ubuntu/arms2.sh:/home/ubuntu/arms2.sh:ro \
    docker.io/library/debian:stable-slim /bin/sh /home/ubuntu/arms2.sh "$name"
  echo "################ $name container exit=$?"
}

run_arm 'A: the gate own bounds, apparmor=unconfined' \
  --init --network=none --memory=4g --cpus=4 --pids-limit=1024 \
  --blkio-weight=10 --cgroup-conf=io.weight=10 --security-opt apparmor=unconfined

run_arm 'B: the gate own bounds, no security-opt (the engine own profile)' \
  --init --network=none --memory=4g --cpus=4 --pids-limit=1024 \
  --blkio-weight=10 --cgroup-conf=io.weight=10

run_arm 'C: the gate own bounds, no security-opt, no --init' \
  --network=none --memory=4g --cpus=4 --pids-limit=1024 \
  --blkio-weight=10 --cgroup-conf=io.weight=10

run_arm 'D: --privileged, apparmor=unconfined, no seccomp' \
  --privileged --security-opt apparmor=unconfined --security-opt seccomp=unconfined
