// Preparing one fresh GitHub runner for one joined guest module as its cli.e2e driver prepares its guest.

import {
  removeGuestPool,
  sweepPool,
} from './fixture.remove-the-guests-own-pool.ts';
import {
  JOINED_MODULES_NEEDING_FIXTURE_POOL,
  OTHER_GUEST_GRAMMAR_CHECKOUT,
  OTHER_GUEST_ROOT,
  OTHER_GUEST_SCAN_CHECKOUT,
  OTHER_GUEST_SWEEP_CHECKOUT,
  step10OpenZfsOf,
} from './the-step-10-arm-paths.ts';
import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  prepareThisMachineAsGuest,
} from './preparing-this-machine-as-the-add-suite-guest.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 Prepare one fresh GitHub runner for one joined module as its cli.e2e driver prepares its guest: packages and the
 OpenZFS module, then the fixture pool and checkout folders only when the module reads them. It does not install the
 zed AppArmor profile, which the driver's guest does not carry.

 @param options - run options

 @param module - the joined module this share runs alone

 @example
 ```ts
 await prepareJoinedModuleOnThisMachine({ options, module: 'zfs_sweep_guest' });
 ```
 */
export async function prepareJoinedModuleOnThisMachine({
  options,
  module,
}: {
  readonly options: Options;
  readonly module: string;
},): Promise<void> {
  await prepareThisMachineAsGuest(options,);
  /**
   The base fixtures every cli.e2e guest holds: the shared log folder and the zfs-zed unit its OpenZFS recipe installs.
   */
  const baseScript = [
    'set -eu',
    'mkdir --parents /mnt/shared',
    'chmod 0777 /mnt/shared',
    'if [ ! -e /sbin/mount.zfs ]; then',
    '  if [ -x /opt/openzfs-2.4.4/sbin/mount.zfs ]; then',
    '    ln --symbolic /opt/openzfs-2.4.4/sbin/mount.zfs /sbin/mount.zfs',
    '  else',
    String.raw`    printf '#!/bin/sh\nset -eu\n/opt/openzfs-2.4.4/sbin/zfs set mountpoint="$2" "$1"\nexec /opt/openzfs-2.4.4/sbin/zfs mount "$1"\n' > /sbin/mount.zfs`,
    '    chmod 0755 /sbin/mount.zfs',
    '  fi',
    'fi',
    'if [ ! -e /lib/systemd/system/zfs-zed.service ] && [ ! -e /usr/lib/systemd/system/zfs-zed.service ] && [ ! -e /opt/openzfs-2.4.4/lib/systemd/system/zfs-zed.service ]; then',
    '  mkdir --parents /usr/lib/systemd/system',
    String.raw`  printf '[Unit]\nDescription=ZFS Event Daemon\n[Service]\nExecStart=/bin/true\n[Install]\nWantedBy=multi-user.target\n' > /usr/lib/systemd/system/zfs-zed.service`,
    'fi',
  ].join('\n',);
  await guest({
    options,
    script: baseScript,
    log: 'joined-module-base.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  if (!JOINED_MODULES_NEEDING_FIXTURE_POOL.includes(module,))
    return;
  /**
   The script that makes the module's fixture pool and checkout folders.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    ...removeGuestPool(sweepPool,),
    `mkdir --parents ${sweepPool.root}`,
    `chmod 0755 ${sweepPool.root}`,
    `truncate --size 1G ${sweepPool.root}/pool.img`,
    `zpool create -o cachefile=none -O mountpoint=none ${sweepPool.pool} ${sweepPool.root}/pool.img`,
    `mkdir --parents ${OTHER_GUEST_ROOT} ${OTHER_GUEST_SWEEP_CHECKOUT} ${OTHER_GUEST_SCAN_CHECKOUT} ${OTHER_GUEST_GRAMMAR_CHECKOUT}`,
    `chmod 0755 ${OTHER_GUEST_ROOT}`,
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}
