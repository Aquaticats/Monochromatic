// Taking down the step 10 pool and recording its versions and logs.
//
// What:  destroys the pool, records what remains below the checkout, writes the versions the add route used and pulls
//        the guest's own logs into the run's log directory.

import { join, } from 'node:path';

import {
  addPool,
  removeGuestPool,
} from './fixture.remove-the-guests-own-pool.ts';
import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import { host, } from './host-commands.ts';
import {
  STEP10_CHECKOUT_PATH,
  step10OpenZfsOf,
} from './the-step-10-arm-paths.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_NEXTEST_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';

//region The step 10 teardown and record

/**
 Take down every mount the arms left, destroy the pool, and record what remains.

 @param options - the run's options

 @param guest - the guest runner the teardown script is sent through

 @throws Error when the teardown script fails in the guest

 @example
 ```ts
 await step10Teardown({ options, guest, });
 ```
 */
export async function step10Teardown({
  options,
  guest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The teardown script the guest runs.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    ...removeGuestPool(addPool,),
    '{ echo "pools after the step 10 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 10 arms:"',
    'zfs list -H -o name -r || true',
    'echo "mounts left below the step 10 checkout:"',
    `grep --fixed-strings " ${STEP10_CHECKOUT_PATH}" /proc/self/mountinfo || true`,
    '} | tee /root/step10-teardown.log',
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step10-teardown.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Record the add arm's versions and pull its logs.

 @param options - the run's options

 @param guest - the guest runner the record scripts are sent through

 @throws Error when a record script or a pull fails

 @example
 ```ts
 await step10Record({ options, guest, });
 ```
 */
export async function step10Record({
  options,
  guest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The environment the versions script reads: the prebuilt route prints the pushed nextest rather than the guest's
   Cargo toolchain, which a `prepare-zfs` guest does not have.
   */
  const versionEnvironment = step10OpenZfsOf(options,);
  /**
   The compiler and runner version lines: the in-guest build prints the Rust toolchain and Cargo nextest, and the
   prebuilt route prints the nextest binary installed with its archive.
   */
  const toolLines = (options.addTestsBuildDir === undefined)
    ? [
      '/root/.cargo/bin/rustc --version',
      '/root/.cargo/bin/cargo nextest --version',
    ]
    : [`${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_NEXTEST_NAME} --version`,];
  /**
   The logs the guest wrote under `/root` that this run copies into its pushed folder and pulls.
   */
  const logNames: readonly string[] = (options.addTestsBuildDir === undefined)
    ? [
      'step10-suite',
      'step10-teardown',
      'step10-versions',
      'step10-wrapper-build',
    ]
    : [
      'step10-suite',
      'step10-teardown',
      'step10-versions',
    ];
  /**
   The script that prints the versions the add route used.
   */
  const versions = [
    'set -eu',
    `export ${versionEnvironment}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'git --version',
    ...toolLines,
    '} | tee /root/step10-versions.log',
  ].join('\n');
  await guest({
    options,
    script: versions,
    log: 'step10-versions.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   The script that copies the guest's own logs into the backend's pushed folder.
   */
  const share = [
    'set -eu',
    `test -d ${options.backend
      .pushedFolder}`,
    `for name in ${logNames.join(
      ' ',
    )}; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend
      .pushedFolder}/; fi; done`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'step10-guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  for (const name of logNames) {
    host({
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
          `${name}.log`,
        ),
      ],
      log: `step10-host-pull-${name}.log`,
    },);
  }
}

//endregion The step 10 teardown and record
