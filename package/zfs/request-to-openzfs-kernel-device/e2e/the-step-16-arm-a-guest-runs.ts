// The step 16 arm: the snapshot batch over a real clone, run inside the throwaway guest.
//
// What:  makes the arm's own unmounted pool, pushes and builds the wrapper's tests, runs the snapshot batch
//        arms, then destroys the pool and records and pulls the logs.

import { join, } from 'node:path';

import {
  batchPool,
  removeGuestPool,
} from './fixture.remove-the-guests-own-pool.ts';
import { batchTestSteps, } from './fixture.run-the-zfs-snapshot-batch-tests.ts';
import { wrapperTestsBuild, } from './build-the-wrapper-tests-in-the-guest.ts';
import {
  OPENZFS_PREFIX,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import { caughtWhile, } from './the-failure-a-step-keeps.ts';
import { host, } from './host-commands.ts';
import {
  oneAfterAnother,
} from './one-after-another.ts';
import { STEP4_OPENZFS, } from './the-step-4-arm-a-guest-runs.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The step 16 arm



/**
 The step 16 arm's fixture root.
 Its datasets are legacy mountpoints, so nothing in this arm is mounted and the arm needs no mount table.
 */
export const STEP16_FIXTURE_ROOT: string = batchPool.root;
/**
 The step 16 pool, a 1 GiB encrypted image like the measurements' fixture.
 */
export const STEP16_POOL: string = batchPool.pool;
/**
 The checkout dataset whose base snapshot every arm's clone is made from.
 */
export const STEP16_CHECKOUT: string = `${STEP16_POOL}/checkout`;
/**
 The unmounted parent every arm's clone is made under.
 */
export const STEP16_CLONE_PARENT: string = `${STEP16_POOL}/clones`;
/**
 The snapshot the arms clone; the arms take their own snapshots of the clone.
 */
export const STEP16_BASE_SNAPSHOT: string = `${STEP16_CHECKOUT}@batch-base`;
/**
 Where the wrapper's packages are unpacked inside the guest.
 */
export const STEP16_WRAPPER_ROOT = '/opt/zfs-step-16-batch-repo';
/**
 The wrapper crate itself, below that root.
 */
export const STEP16_WRAPPER_DIR: string = `${STEP16_WRAPPER_ROOT}/package/git-policy/cli`;
/**
 Make the step 16 pool:
 a 1 GiB encrypted image,
 an unmounted checkout dataset with the base snapshot the arms clone,
 and the unmounted clone parent.
 No mountpoint is ever mounted, so the arm leaves no mount behind and needs no unmount in its teardown.

 @param options - the run's options

 @param guest - the guest runner the pool script is sent through

 @example
 ```ts
 step16Pool({ options, guest, });
 ```
 */
export async function step16Pool({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The step 16 pool script.
   */
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    ...removeGuestPool(batchPool,),
    `mkdir --parents ${STEP16_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP16_FIXTURE_ROOT}`,
    `truncate --size 1G ${STEP16_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP16_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP16_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 ${STEP16_POOL} ${STEP16_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=legacy -o canmount=off ${STEP16_CHECKOUT}`,
    `zfs create -o mountpoint=legacy -o canmount=off ${STEP16_CLONE_PARENT}`,
    `zfs snapshot ${STEP16_BASE_SNAPSHOT}`,
    `zfs list -o name,mountpoint,mounted,canmount -r ${STEP16_POOL}`,
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step16-pool.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 The environment the step 16 arms read inside the guest.

 @param options - the run's options, whose guest name the environment carries

 @returns shell assignments naming the step 16 fixture paths
 */
function step16Environment(options: Options): string {
  return `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST=${options.backend
    .hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_POOL=${STEP16_POOL} `
    +
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_SBIN=${OPENZFS_PREFIX}/sbin`;
}

/**
 Push the wrapper's packages, build the crate's tests inside the guest, and run the step 16 arms.

 @param options - the run's options

 @param guest - the guest runner the arm's script is sent through
 */
async function step16Arms({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  await host(wrapperTestsBuild({
    chosen: options,
    suite: 'batch',
  },),);
  /**
   The shell checks the captured nextest rows even if a guest guard returned successfully.
   */
  const suite = [
    'set -eu',
    `cd ${STEP16_WRAPPER_DIR}`,
    'export HOME=/root',
    `export ${STEP4_OPENZFS}`,
    `export ${step16Environment(options)}`,
    ...batchTestSteps(),
  ].join('\n',);
  await guest({
    options,
    script: suite,
    log: 'step16-suite.log',
    timeout: SUITE_TIMEOUT_MS
  });
}

/**
 What the step 16 pool left behind, then the pool is destroyed.

 @param options - the run's options

 @param guest - the guest runner the teardown script is sent through

 @example
 

 @param options - the run's options

 @param guest - the guest runner the teardown script is sent through
 */
export async function step16Teardown({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that destroys the step 16 pool and records what remains.
   */
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    ...removeGuestPool(batchPool,),
    '{ echo "pools after the step 16 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 16 arms:"',
    'zfs list -H -o name -r || true',
    'echo "mounts left below the step 16 fixture root:"',
    `grep --fixed-strings " ${STEP16_FIXTURE_ROOT}/" /proc/self/mountinfo || true`,
    '} | tee /root/step16-teardown.log',
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step16-teardown.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Record the step 16 run's versions and pull its logs.

 @param options - the run's options

 @param guest - the guest runner the record scripts are sent through

 @example
 

 @param options - the run's options

 @param guest - the guest runner the record scripts are sent through
 */
export async function step16Record({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that prints the step 16 versions.
   */
  const versions = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step16-versions.log',
  ].join('\n');
  await guest({
    options,
    script: versions,
    log: 'step16-versions.log',
    timeout: RECORD_TIMEOUT_MS
  });
  /**
   The script that copies the guest's step 16 logs into the pushed folder.
   */
  const share = [
    'set -eu',
    `test -d ${options.backend
      .pushedFolder}`,
    `for name in step16-suite step16-teardown step16-versions step16-wrapper-build; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend
      .pushedFolder}/; fi; done`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'step16-guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS
  });
  await oneAfterAnother({
    items: [
      'step16-wrapper-build',
      'step16-teardown',
      'step16-versions',
      'step16-suite',
    ],
    run: function pullOne(name: string,): Promise<void> {
      return host({
        options,
        command: 'mvm',
        args: [
          ...options.backend
            .mvmArgumentWords,
          'pull',
          options.name,
          `${options.backend
            .pushedFolder}/${name}.log`,
          join(
            options.logDir,
            `${name}.log`
          )
        ],
        log: `step16-host-pull-${name}.log`,
      });
    },
  },);
}

/**
 Run the whole step 16 arm in the prepared guest and always leave the pool and the fixture root destroyed,
 with the teardown evidence and the logs pulled out even when an arm failed.

 @param options - the run's options

 @param guest - the guest runner the arm's scripts are sent through

 @example
 ```ts
 step16({ options, guest, });
 ```
 */
export async function step16({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The first failure the arms threw, or null when every arm ran.
   */
  const firstFailure: unknown = await caughtWhile(async function runTheStep16Arms(): Promise<void> {
    await step16Pool({
      options,
      guest,
    });
    await step16Arms({
      options,
      guest,
    });
  },);
  /**
   The failure the teardown threw, or null when it completed.
   */
  const teardownFailure: unknown = await caughtWhile(async function runTheStep16Teardown(): Promise<void> {
    await step16Teardown({
      options,
      guest,
    });
  },);
  if (teardownFailure !== null) {
    console.error(
      `Could not remove the snapshot test pool ${STEP16_POOL} on ${options.name}. Inspect the pool and files before retrying.`,
      teardownFailure,
    );
  }
  /**
   The failure the record step threw, or null when it completed.
   */
  const recordFailure: unknown = await caughtWhile(async function runTheStep16Record(): Promise<void> {
    await step16Record({
      options,
      guest,
    });
  },);
  if (recordFailure !== null) {
    console.error(
      `Could not collect all the snapshot test logs from ${options.name}. Check ${options.logDir} for the logs already saved.`,
      recordFailure,
    );
  }
  /**
   The failure the step reports: the first of the arms, teardown or record.
   */
  const failure: unknown = firstFailure ?? teardownFailure
    ?? recordFailure;
  if (failure !== null)
    throw (Error.isError(failure,)) ? failure : new Error('the step 16 arm failed with a value that is no error',);
}


//endregion The step 16 arm
