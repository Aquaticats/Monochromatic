// Preparing one fresh GitHub runner for the joined step 19 underlay and boot-unit guest arms.

import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  step10OpenZfsOf,
} from './the-step-10-arm-paths.ts';
import {
  STEP19_CHECKOUT_DATASET,
  STEP19_CHECKOUT_PATH,
  STEP19_CONTAINER_DATASET,
  STEP19_FIXTURE_ROOT,
  STEP19_HOME_UNDERLAY,
  STEP19_KEY_UNIT,
  STEP19_NESTED_DATASET,
  STEP19_NESTED_MOUNTPOINT,
  STEP19_POOL,
  STEP19_UNDERLAY_DATASET,
  STEP19_UNDERLAY_ENTRY_FOLDER,
} from './the-step-19-joined-module-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 The OpenZFS source folder the runner's preparation unpacked, whose systemd units the boot arm needs.
 */
const OPENZFS_SOURCE_SYSTEMD = '/root/zfs-2.4.4/etc/systemd/system';

/**
 Prepare the runner for a joined step 19 module, answering whether this module was one.

 @param options - run options
 @param module - the joined module this share runs alone
 @returns whether the module was one of the step 19 joined arms

 @example
 ```ts
 await prepareStep19JoinedModuleOnThisMachine({ options, module });
 ```
 */
export async function prepareStep19JoinedModuleOnThisMachine({
  options,
  module,
}: {
  readonly options: Options;
  readonly module: string;
},): Promise<boolean> {
  if (module === 'underlay_entry_immutable_guest_tests') {
    await prepareUnderlayOnThisMachine(options,);
    return true;
  }
  if (module === 'boot_unit_guest_tests') {
    await prepareBootUnitsOnThisMachine(options,);
    return true;
  }
  return false;
}

/**
 Make the step 19 pool and the ZFS dataset the immutable entry folder sits on.

 @param options - run options
 */
async function prepareUnderlayOnThisMachine(options: Options,): Promise<void> {
  /**
   The script that makes the pool and mounts the underlay dataset.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    `mkdir --parents ${STEP19_FIXTURE_ROOT}`,
    `truncate --size 1G ${STEP19_FIXTURE_ROOT}/pool.img`,
    `zpool create -o cachefile=none -O mountpoint=none ${STEP19_POOL} ${STEP19_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=none ${STEP19_POOL}/ROOT`,
    `zfs create -o mountpoint=none ${STEP19_POOL}/ROOT/home`,
    `zfs create -o mountpoint=${STEP19_UNDERLAY_ENTRY_FOLDER} ${STEP19_UNDERLAY_DATASET}`,
    `chmod 0755 ${STEP19_UNDERLAY_ENTRY_FOLDER}`,
    `if test -e ${STEP19_UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout; then chattr -i ${STEP19_UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout 2>/dev/null || true; rm --recursive --force ${STEP19_UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout; fi`,
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-step19-underlay-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Make the step 19 pool, the mounted checkout, the nested dataset, and the provider units the boot arm reads.

 @param options - run options
 */
async function prepareBootUnitsOnThisMachine(options: Options,): Promise<void> {
  /**
   The script that lays out the pool and installs the provider units where systemd reads them.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    `mkdir --parents ${STEP19_FIXTURE_ROOT} ${STEP19_HOME_UNDERLAY}`,
    `chmod 0755 ${STEP19_FIXTURE_ROOT} ${STEP19_HOME_UNDERLAY}`,
    `truncate --size 1G ${STEP19_FIXTURE_ROOT}/pool.img`,
    `zpool create -o cachefile=none -O mountpoint=none ${STEP19_POOL} ${STEP19_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=none ${STEP19_POOL}/ROOT`,
    `zfs create -o mountpoint=none ${STEP19_POOL}/ROOT/home`,
    `zfs create -o mountpoint=${STEP19_CHECKOUT_PATH} -o snapdir=disabled ${STEP19_CHECKOUT_DATASET}`,
    `mount --make-rprivate ${STEP19_CHECKOUT_PATH}`,
    `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled ${STEP19_CONTAINER_DATASET}`,
    `mkdir --parents ${STEP19_NESTED_MOUNTPOINT.slice(0, STEP19_NESTED_MOUNTPOINT.lastIndexOf('/'))}`,
    `zfs create -o mountpoint=${STEP19_NESTED_MOUNTPOINT} -o canmount=noauto ${STEP19_NESTED_DATASET}`,
    `zfs unmount ${STEP19_NESTED_DATASET} || true`,
    `install --mode=0644 ${OPENZFS_SOURCE_SYSTEMD}/zfs-mount.service /etc/systemd/system/zfs-mount.service`,
    `install --mode=0644 ${OPENZFS_SOURCE_SYSTEMD}/zfs-import-cache.service /etc/systemd/system/zfs-import-cache.service`,
    `install --mode=0644 ${OPENZFS_SOURCE_SYSTEMD}/zfs-import.target /etc/systemd/system/zfs-import.target`,
    `install --mode=0644 ${OPENZFS_SOURCE_SYSTEMD}/zfs.target /etc/systemd/system/zfs.target`,
    String.raw`printf '%s\n' '# The key provider this runner has, standing in for the packaged zfs-load-key.service.' '[Unit]' 'Description=Load the ZFS keys this boot can load (stand-in for the packaged unit)' 'DefaultDependencies=no' 'After=zfs-import.target' 'Before=zfs-mount.service' 'ConditionPathIsDirectory=/sys/module/zfs' '' '[Service]' 'Type=oneshot' 'RemainAfterExit=yes' 'ExecStart=/opt/openzfs-2.4.4/sbin/zfs load-key -a' '' '[Install]' 'WantedBy=zfs.target' > /etc/systemd/system/${STEP19_KEY_UNIT}`,
    `chmod 0644 /etc/systemd/system/${STEP19_KEY_UNIT}`,
    'systemctl daemon-reload',
    `systemctl enable zfs.target zfs-import.target zfs-import-cache.service ${STEP19_KEY_UNIT} zfs-mount.service`,
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-step19-boot-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}
