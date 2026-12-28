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
