#!/bin/sh
# What the root of a gate container reaches once every path under /proc is unmasked.
#
# Run as root on a machine whose preparation has run, with the engine's seccomp profile in place.
set -u
exec 2>&1

BOUNDS='--init --network=none --memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10'

echo
echo '################ M1: unmask=ALL, so no overmount stands over /proc'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  --security-opt unmask=ALL \
  docker.io/library/debian:stable-slim /bin/sh -c '
echo "apparmor label: $(cat /proc/self/attr/current)"
echo "capabilities: $(grep CapEff /proc/self/status)"
echo "-- the mounts over /proc"
awk "\$2 ~ /^\\/proc/ {print \$2, \$3, \$4}" /proc/self/mounts
echo "-- what each formerly masked path is, and whether it reads"
for path in /proc/kcore /proc/keys /proc/timer_list /proc/sched_debug /proc/scsi /proc/acpi /proc/sys /proc/sysrq-trigger /proc/interrupts; do
  if test -e "$path"; then
    echo "$path=present"
  else
    echo "$path=absent"
    continue
  fi
done
echo "-- reading the machine own ns_last_pid"
cat /proc/sys/kernel/ns_last_pid 2>&1; echo "read exit=$?"
echo "-- writing ns_last_pid from this container root"
echo 100 > /proc/sys/kernel/ns_last_pid 2>&1; echo "write exit=$?"
echo "-- reading sixteen bytes of /proc/kcore"
dd if=/proc/kcore of=/dev/null bs=16 count=1 2>&1 | tail --lines=1; echo "kcore exit=$?"
echo "-- listing /proc/keys"
wc --lines /proc/keys 2>&1; echo "keys exit=$?"
echo "-- reading the first line of /proc/timer_list"
head --lines=1 /proc/timer_list 2>&1; echo "timer_list exit=$?"
echo "-- the restricted procfs of a namespace of the process own"
unshare --user --map-root-user --pid --fork --mount --propagation private /bin/sh -c "mount -t proc -o subset=pid proc /proc && echo SUBSET_MOUNTED"
echo "subset exit=$?"
'
echo "################ M1 container exit=$?"

echo
echo '################ M2: the gate own start, nothing unmasked, reading the same paths'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  docker.io/library/debian:stable-slim /bin/sh -c '
dd if=/proc/kcore of=/dev/null bs=16 count=1 2>&1 | tail --lines=1; echo "kcore exit=$?"
wc --lines /proc/keys 2>&1; echo "keys exit=$?"
head --lines=1 /proc/timer_list 2>&1; echo "timer_list exit=$?"
head --lines=1 /proc/sched_debug 2>&1; echo "sched_debug exit=$?"
'
echo "################ M2 container exit=$?"
