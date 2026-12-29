// The container layout the shutdown stop-line test runs before its scene.

import {
  OPENZFS_PREFIX,
} from './the-guest-and-openzfs-paths.ts';
import {
  CHECKOUT_DATASET,
  CHECKOUT_PATH,
  CONTAINER_DATASET,
  DIRECT_CHILD_DATASET,
  DIRECT_CHILD_MOUNTPOINT,
  FIXTURE_ROOT,
  KEY_UNIT,
  NESTED_DATASET,
  NESTED_MOUNTPOINT,
  OPEN_ZFS_LIBRARY,
  OPEN_ZFS_PATH,
  POOL,
} from './the-restart-guest-setup-on-this-runner.ts';

/**
 The pool cache path the rendered zfs-import-cache unit reads, under /etc as the template's sysconfdir names.
 */
const STOP_LINE_POOL_CACHE_FILE: string = '/etc/zfs/zpool.cache';

//region The layout script

/**
 The script that lays out the step 19 pool and renders the provider units from the unpacked OpenZFS templates.

 @returns the container shell script text

 @example
 ```ts
 stopLineLayoutScript();
 ```
 */
export function stopLineLayoutScript(): string {
  return [
    'set -eu',
    'mount --make-rprivate /',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    `truncate --size 2G ${FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${FIXTURE_ROOT}/checkout-key`,
    `sync ${FIXTURE_ROOT}/pool.img ${FIXTURE_ROOT}/checkout-key`,
    'mkdir --parents /etc/zfs',
    `zpool create -o cachefile=${STOP_LINE_POOL_CACHE_FILE} -O mountpoint=none ${POOL} ${FIXTURE_ROOT}/pool.img`,
    `cp --force ${STOP_LINE_POOL_CACHE_FILE} ${STOP_LINE_POOL_CACHE_FILE}.restart`,
    `zfs create -o mountpoint=none ${POOL}/ROOT`,
    `zfs create -o mountpoint=none ${POOL}/ROOT/home`,
    `zfs create -o mountpoint=${CHECKOUT_PATH} -o snapdir=disabled -o encryption=aes-256-gcm -o keyformat=raw -o keylocation=file://${FIXTURE_ROOT}/checkout-key ${CHECKOUT_DATASET}`,
    `mount --make-rprivate ${CHECKOUT_PATH}`,
    `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled ${CONTAINER_DATASET}`,
    `zfs create -o mountpoint=${NESTED_MOUNTPOINT} -o canmount=noauto ${NESTED_DATASET}`,
    `zfs unmount ${NESTED_DATASET} || true`,
    `zfs create -o mountpoint=${DIRECT_CHILD_MOUNTPOINT} -o canmount=noauto ${DIRECT_CHILD_DATASET}`,
    `zfs unmount ${DIRECT_CHILD_DATASET} || true`,
    `zfs create -o mountpoint=/var/lib/monochromatic-git-policy-cli ${POOL}/store`,
    'install --directory --owner=root --group=root --mode=0755 /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities',
    `zfs create -o mountpoint=legacy -o canmount=off ${POOL}/nosnap`,
    `zfs create -o mountpoint=legacy -o canmount=off ${POOL}/nosnap/git-worktree-probe`,
    `zfs snapshot ${POOL}/nosnap/git-worktree-probe@ready`,
    `mkdir --parents ${NESTED_MOUNTPOINT.slice(
      0,
      NESTED_MOUNTPOINT.lastIndexOf('/',)
    )}`,
    `git -C ${CHECKOUT_PATH} init --quiet --initial-branch=main`,
    String.raw`git -C ${CHECKOUT_PATH} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet --allow-empty -m 'the step 19 guest layout'`,
    `mkdir --parents ${CHECKOUT_PATH}/.claude/worktrees`,
    `chmod 0755 ${CHECKOUT_PATH}/.claude ${CHECKOUT_PATH}/.claude/worktrees`,
    `zfs allow -l -u 0 snapshot ${CHECKOUT_DATASET}`,
    `zfs allow -d -u 0 clone,mount,destroy ${CHECKOUT_DATASET}`,
    `zfs allow -l -u 0 create,mount ${CONTAINER_DATASET}`,
    `zfs allow -d -u 0 mount,destroy,userprop ${CONTAINER_DATASET}`,
    'mkdir --parents /etc/monochromatic-git-policy-cli',
    `cat > /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc <<'JSONC'`,
    '{',
    '  // written by the restart check on this runner',
    '  "cloneMounts": {',
    `    "checkout": "${CHECKOUT_PATH}",`,
    `    "checkoutDataset": "${CHECKOUT_DATASET}",`,
    `    "parent": "${CONTAINER_DATASET}"`,
    '  }',
    '}',
    'JSONC',
    'chmod 0644 /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc',
    'chown root:root /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc',
    'systemd_templates=/root/zfs-2.4.4/etc/systemd/system',
    'test -f "$systemd_templates/zfs-mount.service.in"',
    'for unit in zfs-mount.service zfs-import-cache.service zfs-import.target zfs.target; do',
    String.raw`  sed --expression='s|@sbindir@|${OPENZFS_PREFIX}/sbin|g' --expression='s|@sysconfdir@|/etc|g' --expression='s|@initconfdir@|/etc/default|g' "$systemd_templates/$unit.in" > "/etc/systemd/system/$unit"`,
    '  chmod 0644 "/etc/systemd/system/$unit"',
    'done',
    String.raw`printf "zfs\n" > /etc/modules-load.d/zfs.conf`,
    String.raw`printf '%s\n' '# The key provider this guest has, standing in for the packaged zfs-load-key.service.' '[Unit]' 'Description=Load the ZFS keys this boot can load (stand-in for the packaged unit)' 'DefaultDependencies=no' 'After=zfs-import.target' 'Before=zfs-mount.service' 'ConditionPathIsDirectory=/sys/module/zfs' '' '[Service]' 'Type=oneshot' 'RemainAfterExit=yes' 'ExecStart=/opt/openzfs-2.4.4/sbin/zfs load-key -a' '' '[Install]' 'WantedBy=zfs.target' > /etc/systemd/system/` + KEY_UNIT,
    `chmod 0644 /etc/systemd/system/${KEY_UNIT}`,
    'systemctl daemon-reload',
    `systemctl enable zfs.target zfs-import.target zfs-import-cache.service ${KEY_UNIT} zfs-mount.service`,
    `test -s ${STOP_LINE_POOL_CACHE_FILE}`,
    `if test "$(zfs get -H -o value keystatus ${CHECKOUT_DATASET})" = unavailable; then zfs load-key ${CHECKOUT_DATASET}; fi`,
  ].join('\n',);
}

//endregion The layout script
