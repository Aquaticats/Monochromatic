// Taking down the step 10 pool and recording its versions and logs.
//
// What:  destroys the pool, records what remains below the checkout, writes the versions the add route used and pulls
//        the guest's own logs into the run's log directory.

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  addPool,
  removeGuestPool,
  sweepPool,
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
 The manifest file inside the backend's pushed folder that names which guest logs the record step found.
 */
const PRESENT_LOGS_MANIFEST = 'step10-present-logs.txt';

/**
 Split a manifest of present log names into present and missing names.

 @param logNames - every log name the record step looks for

 @param manifestText - the manifest's text, one present name per line

 @returns the names that exist and the names that do not

 @example
 ```ts
 presentAndMissingLogs({ logNames: ['a', 'b'], manifestText: 'a\n' });
 ```
 */
export function presentAndMissingLogs({
  logNames,
  manifestText,
}: {
  readonly logNames: readonly string[];
  readonly manifestText: string;
}): {
  readonly present: readonly string[];
  readonly missing: readonly string[];
} {
  /**
   Every name the manifest lists, with blank lines and surrounding whitespace dropped.
   */
  const present = new Set(
    manifestText
      .split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trim();
      },)
      .filter(function hasName(name: string,): boolean {
        return name.length > 0;
      },),
  );
  return {
    present: logNames.filter(function isPresent(name: string,): boolean {
      return present.has(name,);
    },),
    missing: logNames.filter(function isMissing(name: string,): boolean {
      return !present.has(name,);
    },),
  };
}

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
    // A selected module can leave a clone mounted under its fixture; unmount every ZFS mount before destroying pools.
    'for target in $(findmnt --list --noheadings --output TARGET --type zfs | sort --reverse); do umount --force "$target" || umount --lazy --force "$target" || true; done',
    ...removeGuestPool(addPool,),
    ...removeGuestPool(sweepPool,),
    'for pool in $(zpool list -H -o name); do zpool destroy -f "$pool" || true; done',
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
   The backend's pushed folder, where guest logs and their manifest are copied before pulling.
   */
  const { pushedFolder } = options.backend;
  /**
   The log names joined for the guest's shell loop.
   */
  const logNameList = logNames.join(' ',);
  /**
   The script that copies the guest's own logs into the backend's pushed folder and writes their names to a manifest.
   */
  const share = [
    'set -eu',
    `test -d ${pushedFolder}`,
    `: > ${pushedFolder}/${PRESENT_LOGS_MANIFEST}`,
    String.raw`for name in ${logNameList}; do if test -f /root/$name.log; then cp /root/$name.log ${pushedFolder}/; printf '%s\n' "$name" >> ${pushedFolder}/${PRESENT_LOGS_MANIFEST}; fi; done`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'step10-guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  /**
   The manifest's path in the run's log directory.
   */
  const manifestPath = join(
    options.logDir,
    PRESENT_LOGS_MANIFEST,
  );
  host({
    options,
    command: 'mvm',
    args: [
      ...options.backend
        .mvmArgumentWords,
      'pull',
      options.name,
      `${pushedFolder}/${PRESENT_LOGS_MANIFEST}`,
      manifestPath,
    ],
    log: 'step10-host-pull-present-logs.log',
  },);
  /**
   The log names that exist and those that do not, read from the manifest.
   */
  const named = presentAndMissingLogs({
    logNames,
    manifestText: await readFile(
      manifestPath,
      'utf8',
    ),
  },);
  for (const name of named.present) {
    host({
      options,
      command: 'mvm',
      args: [
        ...options.backend
          .mvmArgumentWords,
        'pull',
        options.name,
        `${pushedFolder}/${name}.log`,
        join(
          options.logDir,
          `${name}.log`,
        ),
      ],
      log: `step10-host-pull-${name}.log`,
    },);
  }
  for (const name of named.missing)
    console.log(`zfs add record: no ${name}.log on guest '${options.name}', not pulled`,);
}

//endregion The step 10 teardown and record
