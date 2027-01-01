// Recording the guest's versions, the assertions' environment and the teardown evidence.
//
// What:  runs the versions and teardown scripts in the guest, copies the four logs into the backend's pushed folder,
//        and pulls them into the run's log directory.

import { join, } from 'node:path';

import {
  ACCOUNT,
  FIXTURE_ROOT,
  OPENZFS_PATH,
  OPENZFS_PREFIX,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import { host, } from './host-commands.ts';
import {
  oneAfterAnother,
} from './one-after-another.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Recording the run

/**
 Record versions, the assertions' environment and the teardown evidence.

 @param options - the run's options

 @param guest - the guest runner the record scripts are sent through

 @throws Error when a guest script or a pull fails

 @example
 ```ts
 await record({ options, guest, });
 ```
 */
export async function record({
  options,
  guest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that prints the versions the run used.
   */
  const versions = [
    'set -eu',
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version`,
    'git --version',
    'pahole --version',
    'strace --version | head --lines=1',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/zfs-versions.log',
  ].join('\n');
  await guest({
    options,
    script: versions,
    log: 'guest-versions.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   The script that prints what the suites left behind.
   */
  const teardown = [
    'set -eu',
    '{ echo "pools after the suites:"',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zpool list -H -o name || true`,
    'echo "datasets after the suites:"',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs list -H -o name -r || true`,
    'echo "pool images left:"',
    `find ${FIXTURE_ROOT} -name 'pool.img' -print`,
    '} | tee /root/zfs-teardown.log',
  ].join('\n');
  await guest({
    options,
    script: teardown,
    log: 'guest-teardown.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   The script that copies the four logs into the backend's pushed folder.
   */
  const share = [
    'set -eu',
    `test -d ${options.backend
      .pushedFolder}`,
    `cp /root/zfs-root-suite.log /home/${ACCOUNT}/zfs-account-suite.log /root/zfs-versions.log /root/zfs-teardown.log ${options.backend
      .pushedFolder}/`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   Every log this pull reads from the guest and where it lands in the run's log folder.
   */
  const pulled = [
    [
      `${options.backend
        .pushedFolder}/zfs-root-suite.log`,
      'root-suite.log',
    ],
    [
      `${options.backend
        .pushedFolder}/zfs-account-suite.log`,
      'account-suite.log',
    ],
    [
      `${options.backend
        .pushedFolder}/zfs-versions.log`,
      'versions.log',
    ],
    [
      `${options.backend
        .pushedFolder}/zfs-teardown.log`,
      'teardown.log',
    ],
  ] as const;
  await oneAfterAnother({
    items: pulled,
    run: function pullOne(one: readonly [
      string,
      string
    ],): Promise<void> {
      return host({
        options,
        command: 'mvm',
        args: [
          ...options.backend
            .mvmArgumentWords,
          'pull',
          options.name,
          one[0],
          join(
            options.logDir,
            one[1],
          ),
        ],
        log: `host-pull-${one[1]}`,
      },);
    },
  },);
}

//endregion Recording the run
