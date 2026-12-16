#!/bin/sh
# What one container answers about a user namespace of the process's own, with the diagnostics that name the layer that
# refused it: the AppArmor label the container's processes carry, the capabilities they hold, and the kernel's own
# restriction on unprivileged user namespaces.
#
# Run inside a container as `sh /home/ubuntu/arms2.sh <name>`, with both streams on one descriptor so the lines stay in
# order.
set -u
exec 2>&1

echo "== context: $1"
echo "kernel: $(uname --kernel-release)"
echo "os: $(. /etc/os-release && echo "$PRETTY_NAME")"
echo "id: $(id)"
echo "apparmor label: $(cat /proc/self/attr/current 2>/dev/null || echo none)"
echo "uid_map: $(cat /proc/self/uid_map | tr '\n' ' ')"
echo "gid_map: $(cat /proc/self/gid_map | tr '\n' ' ')"
echo "setgroups: $(cat /proc/self/setgroups 2>/dev/null || echo none)"
echo "capabilities: $(grep CapEff /proc/self/status)"
for knob in /proc/sys/kernel/apparmor_restrict_unprivileged_userns /proc/sys/kernel/unprivileged_userns_clone /proc/sys/user/max_user_namespaces /proc/sys/kernel/yama/ptrace_scope; do
  if test -r "$knob"; then echo "knob $knob=$(cat "$knob")"; else echo "knob $knob=absent"; fi
done
echo "unshare program: $(command -v unshare) $(unshare --version 2>&1 | head -1)"

echo '-- arm 1: unshare --user true'
unshare --user true
echo "arm1 exit=$?"

echo '-- arm 2: unshare --user --map-root-user true'
unshare --user --map-root-user true
echo "arm2 exit=$?"

echo '-- arm 3: user+pid+mount private, subset=pid at /proc'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  /bin/sh -c 'mount -t proc -o subset=pid proc /proc && echo SUBSET_MOUNTED'
echo "arm3 exit=$?"

echo '-- arm 4: user+mount private, a tmpfs'
unshare --user --map-root-user --mount --propagation private \
  /bin/sh -c 'mkdir --parents /mnt/t && mount -t tmpfs none /mnt/t && echo TMPFS_MOUNTED'
echo "arm4 exit=$?"

echo '-- arm 5: user+pid+mount private, a full procfs at /proc'
unshare --user --map-root-user --pid --fork --mount --propagation private \
  /bin/sh -c 'mount -t proc proc /proc && echo FULL_MOUNTED'
echo "arm5 exit=$?"

echo '-- arm 6: the mounts over /proc here'
awk '$2 ~ /^\/proc/ {print $2, $3, $4}' /proc/self/mounts
echo "arm6 exit=$?"
