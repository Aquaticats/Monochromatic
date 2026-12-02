#!/bin/sh
# What the root of a gate container reaches when every path under /proc is unmasked and the capability that answers
# Ubuntu's user-namespace restriction is added.
set -u
exec 2>&1

BOUNDS='--init --network=none --memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10'

echo "apparmor_restrict_unprivileged_userns=$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"
echo
echo '################ M3: unmask=ALL plus --cap-add=SYS_ADMIN'
# shellcheck disable=SC2086
podman run --rm $BOUNDS \
  --security-opt apparmor=unconfined \
  --security-opt unmask=ALL \
  --cap-add=SYS_ADMIN \
  docker.io/library/debian:stable-slim /bin/sh -c '
echo "capabilities: $(grep CapEff /proc/self/status)"
echo "-- writing ns_last_pid from this container root"
echo 100 > /proc/sys/kernel/ns_last_pid 2>&1; echo "write exit=$?"
cat /proc/sys/kernel/ns_last_pid 2>&1
echo "-- reading sixteen bytes of /proc/kcore"
dd if=/proc/kcore of=/dev/null bs=16 count=1 2>&1 | tail --lines=1; echo "kcore exit=$?"
echo "-- writing /proc/sys/kernel/printk from this container root"
echo "4 4 1 7" > /proc/sys/kernel/printk 2>&1; echo "printk write exit=$?"
echo "-- the restricted procfs of a namespace of the process own"
unshare --user --map-root-user --pid --fork --mount --propagation private /bin/sh -c "mount -t proc -o subset=pid proc /proc && echo SUBSET_MOUNTED"
echo "subset exit=$?"
'
echo "################ M3 container exit=$?"
