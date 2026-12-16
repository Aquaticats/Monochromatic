#!/bin/sh
# What a container of the gate's bounds can reach when only `/proc/sys` and `/proc/sysrq-trigger` are unmasked.
#
# Run as root on a machine whose preparation has run, with the engine's seccomp profile in place.
set -u
exec 2>&1

BOUNDS='--init --network=none --memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10'

echo
echo '################ L1: only /proc/sys and /proc/sysrq-trigger unmasked'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  --security-opt unmask=/proc/sys \
  --security-opt unmask=/proc/sysrq-trigger \
  --security-opt seccomp=/usr/share/containers/seccomp.json \
  docker.io/library/debian:stable-slim /bin/sh -c '
echo "apparmor label: $(cat /proc/self/attr/current)"
echo "capabilities: $(grep CapEff /proc/self/status)"
echo "-- the mounts over /proc"
awk "\$2 ~ /^\\/proc/ {print \$2, \$3, \$4}" /proc/self/mounts
echo "-- what each masked path is now"
for path in /proc/kcore /proc/keys /proc/timer_list /proc/acpi /proc/scsi /proc/latency_stats /proc/interrupts /proc/sys /proc/sysrq-trigger; do
  if test -e "$path"; then echo "$path=present"; else echo "$path=absent"; fi
done
echo "-- reading the machine own ns_last_pid from this container"
cat /proc/sys/kernel/ns_last_pid 2>&1; echo "read exit=$?"
echo "-- writing it from this container root, which is not in a namespace of its own"
echo 100 > /proc/sys/kernel/ns_last_pid 2>&1; echo "write exit=$?"
echo "-- writing it from a user namespace and PID namespace of the process own"
unshare --user --map-root-user --pid --fork /bin/sh -c "echo 200 > /proc/sys/kernel/ns_last_pid 2>&1; echo namespace-write exit=\$?"
echo "-- the restricted procfs of a namespace of the process own"
unshare --user --map-root-user --pid --fork --mount --propagation private /bin/sh -c "mount -t proc -o subset=pid proc /proc && echo SUBSET_MOUNTED"
echo "subset exit=$?"
'
echo "################ L1 container exit=$?"

echo
echo '################ L2: the gate own start, nothing unmasked, for the same lines'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  docker.io/library/debian:stable-slim /bin/sh -c '
echo "-- what each masked path is now"
for path in /proc/kcore /proc/keys /proc/timer_list /proc/acpi /proc/scsi /proc/latency_stats /proc/interrupts /proc/sys /proc/sysrq-trigger; do
  if test -e "$path"; then echo "$path=present"; else echo "$path=absent"; fi
done
echo "-- writing the machine own ns_last_pid from this container root"
echo 100 > /proc/sys/kernel/ns_last_pid 2>&1; echo "write exit=$?"
'
echo "################ L2 container exit=$?"
