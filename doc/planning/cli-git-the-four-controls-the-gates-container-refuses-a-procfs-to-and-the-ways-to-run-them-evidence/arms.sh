#!/bin/sh
# What one context answers for a procfs of a PID namespace of the process's own.
#
# Run as `sh arms.sh <the name of this context>`, once on the machine's own kernel and once inside a container of the
# gate's own bounds. The arms are the ones the troubleshooting record's harness has, so a line here can be compared with
# a line there.
#
# Every arm is a namespace of its own and nothing on the machine changes.
set -u

echo "== context: $1"
echo "== kernel: $(uname --kernel-release)"
echo '== the mounts over /proc here'
awk '$2 ~ /^\/proc/ {print $2, $3, $4}' /proc/self/mounts

echo '== a: the crate own line: user+pid+mount, subset=pid at /proc'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  /bin/sh -c 'mount -t proc -o subset=pid proc /proc && echo SUBSET_MOUNTED'
echo "a exit=$?"

echo '== b: user+pid+mount, a full procfs at /proc'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  /bin/sh -c 'mount -t proc proc /proc && echo FULL_MOUNTED'
echo "b exit=$?"

echo '== c: user+pid+mount, a full procfs at a folder of the process own'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  /bin/sh -c 'mkdir --parents /mnt/full && mount -t proc proc /mnt/full && echo FULL_ELSEWHERE_MOUNTED'
echo "c exit=$?"

echo '== d: a tmpfs in a user and mount namespace of the process own'
unshare --user --map-root-user --mount --propagation private \
  /bin/sh -c 'mkdir --parents /mnt/tmpfs && mount -t tmpfs none /mnt/tmpfs && echo TMPFS_MOUNTED'
echo "d exit=$?"

echo '== e: unshare --mount-proc, the way the four controls failed before'
unshare --user --map-root-user --pid --fork --mount-proc /bin/true
echo "e exit=$?"

echo '== f: the namespace counter written from a namespace of the process own'
unshare --user --map-root-user --pid --fork \
  /bin/sh -c 'echo 100 > /proc/sys/kernel/ns_last_pid && echo COUNTER_WRITTEN'
echo "f exit=$?"

echo '== g: the restricted view at /proc, then what it shows'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  /bin/sh -c 'mount -t proc -o subset=pid proc /proc && ls /proc && ls /proc/sys'
echo "g exit=$?"
