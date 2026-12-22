/**
 The plan's boot arms in a guest:

 - every file the plan writes, installed where systemd reads it and enabled, with the guest's own reboot after it, and
   what the manager made of it read back from the boot that followed;
 - one managed clone with durable intent, made through the release writers the add route uses, and the same reading
   after a second reboot, where the gate must have attached it again;
 - three boots whose provider did not deliver the checkout, one each for the pool's import, the checkout's key and the
   checkout's own mount, where nothing attaches a clone and nothing creates a mountpoint folder in the home underlay.

 A reboot ends the command that asked for it, so the request is sent for its status rather than for its answer, and the
 wait is a poll bounded by a deadline (`AGENTS.md` rule `BWL`, `PWT`).

 @example
 ```ts
 await installThePlan({ chosen });
 await rebootTheGuest({ chosen });
 await readTheBoot({ chosen, expect: 'healthy' });
 ```
 */

import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import {
  checkoutPath,
  checkoutDataset,
  directChildMountpoint,
  fixtureRoot,
  nestedMountpoint,
  openZfsSbin,
  pool,
} from './fixture.ts';

import { poolCacheFile, } from './layout.ts';

import {
  rebootTheGuest,
  readTheBoot,
} from './boot-the-boot-steps.ts';

export {
  installThePlan,
  makeTheClone,
  rebootTheGuest,
  readTheBoot,
  removeThePlan,
} from './boot-the-boot-steps.ts';

/**
 What one failing provider looks like between two boots: the guest side that breaks the piece this arm is about, and the
 guest side that puts it back so the next arm starts from the healthy layout.
 */
type FailingProvider = {
  /**
   The arm's own name, which its logs carry.
   */
  readonly name: string;
  /**
   What breaks, run before the reboot.
   */
  readonly breaks: readonly string[];
  /**
   What puts it back, run after the reading.
   */
  readonly restores: readonly string[];
};

/**
 The three providers a boot can be refused by, in the order the plan names them: the pool's import, the checkout's key
 and the checkout's own mount.
 */
const failingProviders: readonly FailingProvider[] = [
  {
    name: 'import',
    breaks: [
      `zfs unmount ${nestedMountpoint} > /dev/null 2>&1 || true`,
      `zfs unmount ${directChildMountpoint} > /dev/null 2>&1 || true`,
      `zpool export -f ${pool}`,
      `rm --force ${poolCacheFile}`,
    ],
    restores: [
      `zpool import -d ${fixtureRoot} ${pool}`,
      `zpool set cachefile=${poolCacheFile} ${pool}`,
      // The checkout is encrypted and this boot imported no pool, so nothing loaded its key: the key provider the plan
      // installs runs at boot, and a boot that could not import this pool never reached it. `zfs mount -a` without the
      // key answers `mount failed: Unknown error 5005` for the checkout and mounts nothing.
      'zfs load-key -a',
      'zfs mount -a',
      `mount --make-rprivate ${checkoutPath}`,
    ],
  },
  {
    name: 'key',
    breaks: [
      `zfs unmount ${nestedMountpoint} > /dev/null 2>&1 || true`,
      `zfs unmount ${directChildMountpoint} > /dev/null 2>&1 || true`,
      `findmnt --noheadings --raw --output TARGET,SOURCE --submounts ${checkoutPath}`,
      `umount --recursive ${checkoutPath}`,
      `mv ${fixtureRoot}/checkout-key ${fixtureRoot}/checkout-key.aside`,
    ],
    restores: [
      `mv ${fixtureRoot}/checkout-key.aside ${fixtureRoot}/checkout-key`,
      `zfs load-key ${checkoutDataset}`,
      `zfs mount ${checkoutDataset}`,
      `mount --make-rprivate ${checkoutPath}`,
    ],
  },
  {
    name: 'checkout-mount',
    breaks: [
      `zfs unmount ${nestedMountpoint} > /dev/null 2>&1 || true`,
      `zfs unmount ${directChildMountpoint} > /dev/null 2>&1 || true`,
      `findmnt --noheadings --raw --output TARGET,SOURCE --submounts ${checkoutPath}`,
      `umount --recursive ${checkoutPath}`,
      `zfs set canmount=off ${checkoutDataset}`,
    ],
    restores: [
      `zfs set canmount=on ${checkoutDataset}`,
      `zfs mount ${checkoutDataset}`,
      `mount --make-rprivate ${checkoutPath}`,
    ],
  },
];

/**
 The guest script one failing provider's half runs.

 @param lines - the commands the half runs

 @param header - which half it is, for the log's own first line

 @returns the shell script

 @example
 ```ts
 failingHalf({ lines: ['zpool export -f zfsstep19'], header: 'break import' });
 ```
 */
function failingHalf({
  lines,
  header,
}: {
  readonly lines: readonly string[];
  readonly header: string;
}): string {
  return [
    `export PATH=${[openZfsSbin,].concat([
      '/usr/local/sbin',
      '/usr/local/bin',
      '/usr/sbin',
      '/usr/bin',
      '/sbin',
      '/bin',
    ],)
      .join(':')}`,
    'export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib',
    'set -eu',
    `echo "STEP19-FAILING half=${header}"`,
    ...lines,
  ].join('\n',);
}

/**
 Run the plan's three failing boots: break one provider, reboot, read, put it back.

 @param chosen - the run's guest and log folder

 @returns what every step wrote, one entry per line

 @throws GuestDriverError naming the step that refused, or the marker a reading lacks

 @example
 ```ts
 const said = await theFailingBoots({ chosen });
 ```
 */
export async function theFailingBoots({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<readonly string[]> {
  return await failEachProvider({
    chosen,
    providers: failingProviders,
    said: [],
  },);
}

/**
 Break one provider, reboot, read the boot that was refused and put the provider back, then the next one.

 Why a call of its own:
  a failing boot is a reboot,
 so one arm ends before the next one starts,
 and each provider's layout is restored before the next is broken.

 @param chosen - the run's guest and log folder

 @param providers - the providers this run has not reached yet

 @param said - what the steps before this one wrote

 @returns every step's log, in the order the boots ran

 @throws GuestDriverError naming the step that refused, or the marker a reading lacks

 @example
 ```ts
 await failEachProvider({ chosen, providers: failingProviders, said: [] });
 ```
 */
async function failEachProvider({
  chosen,
  providers,
  said,
}: {
  readonly chosen: GuestFacts;
  readonly providers: readonly FailingProvider[];
  readonly said: readonly string[];
},): Promise<readonly string[]> {
  /**
   The provider this call breaks and puts back, absent when every one was reached.
   */
  const [provider, ...rest] = providers;
  if (provider === undefined)
    return said;
  /**
   What the step that broke the provider wrote.
   */
  const broke = await guest({
    chosen,
    script: failingHalf({
      lines: provider.breaks,
      header: `break-${provider.name}`,
    },),
    log: `guest-step19-break-${provider.name}.log`,
    timeoutMilliseconds: 300_000,
  },);
  await rebootTheGuest({ chosen, },);
  /**
   What the reading after the refusing boot wrote.
   */
  const read = await readTheBoot({
    chosen,
    expect: 'failed',
  },);
  /**
   What the step that put the provider back wrote.
   */
  const restored = await guest({
    chosen,
    script: failingHalf({
      lines: provider.restores,
      header: `restore-${provider.name}`,
    },),
    log: `guest-step19-restore-${provider.name}.log`,
    timeoutMilliseconds: 300_000,
  },);
  return await failEachProvider({
    chosen,
    providers: rest,
    said: [
      ...said,
      broke,
      read,
      restored,
    ],
  },);
}
