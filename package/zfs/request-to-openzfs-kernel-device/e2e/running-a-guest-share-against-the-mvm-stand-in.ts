// Running one guest share against the stand-in `mvm`, for the check that a guest is destroyed when its share ends or fails.
//
// What:  gives the share its own home and stand-in state, writes a minimal complete build folder, runs the recipe's
//        own `runOneGuestShare`, and reads every `mvm` call and every machine the stand-in still holds.
// Why a stand-in: a real guest costs a rented machine and minutes, while the behavior under test is whether the
//        recipe's destroy call runs on both the ending and the failing path. No claim about real `mvm` rests on this.

import {
  mkdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  GUEST_BACKENDS,
  type GuestBackendKind,
} from './guest-backend.ts';
import {
  runOneGuestShare,
  type GuestShareResult,
} from './one-add-suite-guest-share.ts';
import {
  PREPARE_FOR_PREBUILT_TESTS,
} from './the-guest-and-openzfs-paths.ts';
import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  zfsAddTestsBuildFiles,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';

//region Constants

/**
 The stand-in `mvm` the fixture puts on its private search path.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 The control files every scenario writes so the stand-in never reads a missing one.
 */
const CONTROL_NAMES: readonly string[] = [
  'create-exit',
  'create-message',
  'create-records-machine',
  'create-sleep-ms',
  'create-state',
  'destroy-attempted',
  'destroy-refusal',
  'destroy-taken-away-once',
  'disappear-after-listings',
  'exec-exit',
  'exec-message',
  'exec-stdout',
  'list-exit',
  'list-exit-after-destroy',
  'listings-seen',
];

/**
 The fake archive bytes the minimal build folder holds.
 */
const FAKE_ARCHIVE_BYTES = 'stand-in nextest archive bytes\n';

/**
 The fake test list the minimal build holds, naming one add-suite test.
 */
const FAKE_TEST_NAME = 'zfs_add_guest::a_test';

/**
 The fake nextest log the stand-in pull leaves in place, proving the suite share reached the destroy step.
 */
const FAKE_SUITE_LOG = `        PASS [ 1.000s] (1/1) pkg::native_binary ${FAKE_TEST_NAME}\n────────────\n     Summary [ 1.000s] 1 tests run: 1 passed, 0 failed\n`;

//endregion Constants

//region The fixture's answer

/**
 What one fixture run answered: the share's result, every stand-in call, and every machine line left.
 */
export type StandInShareAnswer = {
  readonly result: GuestShareResult;
  readonly calls: readonly string[];
  readonly machines: readonly string[];
};

/**
 Read the call log and machine store of one stand-in folder.

 @param stateFolder - folder holding the stand-in's calls.txt and machines.txt

 @returns the non-empty call lines and non-empty machine lines
 */
async function readStandInState(stateFolder: string,): Promise<{
  readonly calls: readonly string[];
  readonly machines: readonly string[];
}> {
  /**
   Every line of the stand-in's call log.
   */
  const calls = (await readFile(
    join(
      stateFolder,
      'calls.txt',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  /**
   Every line of the stand-in's machine store.
   */
  const machines = (await readFile(
    join(
      stateFolder,
      'machines.txt',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  return {
    calls,
    machines,
  };
}

/**
 Write the minimal build folder a prebuilt share install reads.

 @param buildDirectory - folder the share's install step reads

 @param logDirectory - attempt folder the pulled suite log is written to
 */
async function writeShareWorld({
  buildDirectory,
  logDirectory,
}: {
  readonly buildDirectory: string;
  readonly logDirectory: string;
}): Promise<void> {
  await mkdir(
    buildDirectory,
    { recursive: true, },
  );
  await Promise.all(
    zfsAddTestsBuildFiles({ buildDirectory, },)
      .map(async function writeOne(file: { readonly localPath: string }): Promise<void> {
        await mkdir(
          dirname(file.localPath,),
          { recursive: true, },
        );
        /**
         Where this build file is written.
         */
        const { localPath } = file;
        await writeFile(
          localPath,
          (localPath.endsWith(ZFS_ADD_TESTS_ARCHIVE_NAME,)) ? FAKE_ARCHIVE_BYTES : 'stand-in\n',
        );
      },),
  );
  await mkdir(
    logDirectory,
    { recursive: true, },
  );
  await writeFile(
    join(
      logDirectory,
      'step10-suite.log',
    ),
    FAKE_SUITE_LOG,
  );
}

//endregion The fixture's answer

//region Running one share

/**
 Run one guest share with the stand-in `mvm`, with either a successful ending or a prepare failure.

 @param folder - the check's own home folder, under which this fixture works

 @param name - scenario name, used for folders and the guest name

 @param ending - whether the share ends successfully or fails in prepare

 @param destroyRefusal - what the stand-in's destroy answers instead of removing the machine, or empty text

 @param destroyTakenAwayOnce - whether the provider takes the guest back before the first destroy, so that
 *   destroy answers as one of a machine already gone
 *
 * @param listFailsAfterDestroy - whether a listing asked for after a destroy cannot be read
 *
 * @param backendKind - backend the share's guest is made on, Beam when none is named

 @param accountOnly - whether this share runs only the delegated account arm

 @returns the share result and the stand-in's calls and remaining machines

 @example
 ```ts
 await runAOneGuestShareWithStandIn({ folder, name: 'share-ends', ending: 'ends' });
 ```
 */
export async function runAOneGuestShareWithStandIn({
  folder,
  name,
  ending,
  destroyRefusal = '',
  destroyTakenAwayOnce = false,
  listFailsAfterDestroy = false,
  backendKind = 'beam',
  accountOnly = false,
}: {
  readonly folder: string;
  readonly name: string;
  readonly ending: 'ends' | 'prepare-fails';
  readonly destroyRefusal?: string;
  readonly destroyTakenAwayOnce?: boolean;
  readonly listFailsAfterDestroy?: boolean;
  readonly backendKind?: GuestBackendKind;
  readonly accountOnly?: boolean;
},): Promise<StandInShareAnswer> {
  /**
   The folder this scenario keeps its stand-in state and logs in.
   */
  const work = join(
    folder,
    name,
  );
  /**
   The stand-in's private executable folder.
   */
  const bin = join(
    work,
    'bin',
  );
  /**
   The stand-in's state, store and call log folder.
   */
  const state = join(
    work,
    'state',
  );
  /**
   The logs the share and its guest steps write.
   */
  const logDirectory = join(
    work,
    'logs',
  );
  /**
   Where the share's guest attempts keep their logs.
   */
  const attemptFolder = join(
    logDirectory,
    'guests',
    name,
    'attempt-1',
  );
  /**
   The minimal complete build folder the install reads.
   */
  const buildDirectory = join(
    work,
    'add-tests-build',
  );
  await rm(
    work,
    {
      recursive: true,
      force: true,
    },
  );
  await Promise.all([
    bin,
    state,
    logDirectory,
  ].map(async function oneFolder(each: string,): Promise<void> {
    await mkdir(
      each,
      { recursive: true, },
    );
  },));
  await symlink(
    STAND_IN,
    join(
      bin,
      'mvm',
    ),
  );
  await symlink(
    process.execPath,
    join(
      bin,
      'node',
    ),
  );
  /**
   The control values this scenario sets, beside the machine store and call log.
   */
  const scenarioControls: Readonly<Record<string, string>> = {
    'create-records-machine': 'yes',
    ...((destroyRefusal === '') ? {} : { 'destroy-refusal': destroyRefusal, }),
    ...(destroyTakenAwayOnce ? { 'destroy-taken-away-once': 'yes', } : {}),
    ...(listFailsAfterDestroy ? { 'list-exit-after-destroy': '1', } : {}),
  };
  await Promise.all(
    CONTROL_NAMES.map(async function oneControl(controlName: string,): Promise<void> {
      await writeFile(
        join(
          state,
          controlName,
        ),
        scenarioControls[controlName] ?? '',
      );
    },),
  );
  await writeFile(
    join(
      state,
      'machines.txt',
    ),
    '',
  );
  await writeFile(
    join(
      state,
      'calls.txt',
    ),
    '',
  );
  await writeShareWorld({
    buildDirectory,
    logDirectory: attemptFolder,
  },);
  /**
   The environment this check changes, read once so each property access is a single member step.
   */
  const environment = process.env;
  /**
   The environment's previous search path, restored when the share ends.
   */
  const previousPath = environment.PATH ?? '';
  /**
   The environment's previous stand-in root, restored when the share ends.
   */
  const previousRoot = environment.MVM_STAND_IN_ROOT ?? '';
  /**
   The environment's previous suite owner process number, restored when the share ends.
   */
  const previousOwner = environment.ZFS_SUITE_OWNER_PID ?? '';
  environment.PATH = bin;
  environment.MVM_STAND_IN_ROOT = state;
  environment.ZFS_SUITE_OWNER_PID = String(process.pid,);
  /**
   Restores the environment when this function leaves scope.
   */
  using restoredEnvironment = {
    [Symbol.dispose]: function restore(): void {
      environment.PATH = previousPath;
      environment.MVM_STAND_IN_ROOT = previousRoot;
      environment.ZFS_SUITE_OWNER_PID = previousOwner;
    },
  };
  /**
   The share's options, with a custom-template prepare that only sends guest scripts when the ending succeeds.
   */
  const options = {
    step: PREPARE_FOR_PREBUILT_TESTS,
    name,
    logDir: logDirectory,
    crate: '/repo/package/zfs/request-to-openzfs-kernel-device',
    wrapperCrate: '/repo',
    keepGuest: false,
    addTestsBuildDir: buildDirectory,
    vmNeeds: [],
    ...((ending === 'ends') ? {
      image: 'Ubuntu 24.04',
      kernelRelease: '6.8.0-147-generic',
    } : {}),
    backend: GUEST_BACKENDS[backendKind],
  };
  /**
   The share result after the share ends or fails.
   */
  const result = await runOneGuestShare({
    options,
    share: {
      name,
      index: 0,
      module: accountOnly ? 'add-account' : 'add-family',
      names: [FAKE_TEST_NAME,],
      runsAccount: accountOnly,
      accountOnly,
      joinedShare: false,
      libraryShare: false,
    },
    archivePromise: Promise.resolve({
      ok: true,
      errorText: '',
    },),
  },);
  /**
   What the stand-in logged and still holds after the share.
   */
  const standIn = await readStandInState(state,);
  return {
    result,
    ...standIn,
  };
}

//endregion Running one share
