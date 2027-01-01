// The folders, stand-in programs and run helper of the prebuilt ZFS add test build check.
//
// What:
//  gives the check a home and work folder of its own,
//  holds the stand-in `podman`, `rustc`, `cargo-nextest` and `pants` programs,
//  reads their call logs,
//  and runs one prebuilt arm through the stand-in `mvm`.

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  runTheGuestRecipe,
  type Run,
} from './running-the-create-step.ts';

//region The shared disk weight module

/**
 The shape of the shared container-limit module this check loads at run time.
 */
type DiskWeightModule = {
  /**
   The disk weight options the shared lowest weight answers with.
   */
  readonly diskWeightArguments: () => readonly string[];
};

/**
 Whether an imported value has the disk weight arguments function this check calls.

 @param value - the value a dynamic import answered

 @returns whether it has the `diskWeightArguments` function

 @example
 ```ts
 isDiskWeightModule({ diskWeightArguments: () => [] }); // true
 ```
 */
function isDiskWeightModule(value: unknown,): value is DiskWeightModule {
  if (((typeof value) !== 'object') || (value === null))
    return false;
  if (!('diskWeightArguments' in value))
    return false;
  return (typeof value.diskWeightArguments) === 'function';
}

/**
 The shared lowest disk weight of `package/container-limit/core`, loaded at run time because this package's TypeScript
 project holds only its own files (its `rootDir` is the package directory), as `build-gate-image.ts` loads its bounds.
 */
const diskWeightModule: unknown = await import(
  new URL(
    '../../../container-limit/core/src/index.ts',
    import.meta.url,
  ).href,
);
if (!isDiskWeightModule(diskWeightModule,))
  throw new Error('the shared container-limit module has no diskWeightArguments function',);

/**
 The disk weight options the shared lowest weight answers with on this machine.
 */
export const diskWeightArguments: () => readonly string[] = diskWeightModule.diskWeightArguments;

//endregion The shared disk weight module

//region The check's own folder and stand-ins

/**
 The home every subject this check starts is given, so no stand-in or log reaches the account's home.
 */
const { folder, } = await useTheHomeACheckWritesUnder({ name: 'zfs-add-tests-build', },);

/**
 The home folder this check's subject and stand-ins write under.
 */
export const THE_ZFS_ADD_TESTS_BUILD_CHECK_FOLDER: string = folder;

/**
 The work folder inside that home, holding the fake toolchains, call logs and the build folder.
 */
export const WORK: string = join(
  folder,
  'zfs-add-tests-build',
);

/**
 The build folder `zfs-add-build` writes and every arm step reads.
 */
export const BUILD_DIRECTORY: string = join(
  WORK,
  'add-tests-build',
);

/**
 Where the stand-in `podman` records its arguments, one per line.
 */
export const PODMAN_CALLS: string = join(
  WORK,
  'podman-calls.txt',
);

/**
 Where the stand-in `pants` records its arguments, one per line.
 */
export const PANTS_CALLS: string = join(
  WORK,
  'pants-calls.txt',
);

/**
 The fake Rust sysroot the stand-in `rustc` answers, so no real toolchain path is read.
 */
export const FAKE_RUST_SYSROOT: string = join(
  WORK,
  'rust-sysroot',
);

/**
 The toy archive contents the stand-in `podman` writes where the real build writes its archive.
 */
const FAKE_ARCHIVE_BYTES = 'stand-in nextest archive bytes\n';

/**
 The stand-in programs the recipe's host commands reach, on a `PATH` that holds nothing else.
 */
export const STAND_IN_PROGRAMS: Readonly<Record<string, string>> = {
  podman: `${[
    '#!/bin/sh',
    `printf '%s\\n' "$@" > '${PODMAN_CALLS}'`,
    `printf '${FAKE_ARCHIVE_BYTES}' > '${BUILD_DIRECTORY}/${ZFS_ADD_TESTS_ARCHIVE_NAME}'`,
    'exit 0',
  ].join('\n',)  }\n`,
  rustc: `${[
    '#!/bin/sh',
    `printf '%s\\n' '${FAKE_RUST_SYSROOT}'`,
    'exit 0',
  ].join('\n',)  }\n`,
  'cargo-nextest': `${[
    '#!/bin/sh',
    String.raw`printf 'cargo-nextest 0.9.154\n'`,
    'exit 0',
  ].join('\n',)  }\n`,
  pants: `${[
    '#!/bin/sh',
    `printf '%s\\n' "$@" >> '${PANTS_CALLS}'`,
    'exit 0',
  ].join('\n',)  }\n`,
};

/**
 Read the recipe's calls logged in one of the stand-in files.

 @param path - the call log a stand-in wrote

 @returns every logged line that holds text

 @example
 ```ts
 await loggedCalls(PODMAN_CALLS); // ['run', '--memory', '6g']
 ```
 */
export async function loggedCalls(path: string,): Promise<readonly string[]> {
  try {
    return (await readFile(
      path,
      'utf8',
    ))
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line.length > 0;
      },);
  }
  catch (caught) {
    if (Error.isError(caught,)
      && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return [];
    throw caught;
  }
}

//endregion The check's own folder and stand-ins

//region Running one prebuilt arm

/**
 The scenario's one machine name, with an empty control set so the stand-in answers every call successfully.
 Each arm run replaces the store and call log, and the checks read that run's calls.
 */
const emptyControls = {};

/**
 One arm run, with the prebuilt build folder named.

 @param step - recipe arm step to drive

 @param machineName - guest name for this run

 @param controls - stand-in mvm controls this run needs

 @returns the recipe run's outcome and recorded mvm calls

 @example
 ```ts
 await runPrebuiltArm({ step: 'zfs-add-arm', machineName: 'guest-one' });
 ```
 */
export async function runPrebuiltArm({
  step,
  machineName,
  controls = emptyControls,
}: {
  readonly step: string;
  readonly machineName: string;
  readonly controls?: Readonly<Record<string, string>>;
},): Promise<Run> {
  await writeFile(
    PANTS_CALLS,
    '',
  );
  return runTheGuestRecipe({
    scenario: {
      name: `${step} on ${machineName} with the prebuilt build`,
      backend: 'libvirt',
      machineName,
      controls,
    },
    step,
    extraArguments: [
      '--add-tests-build-dir',
      BUILD_DIRECTORY,
    ],
    standInPrograms: STAND_IN_PROGRAMS,
  },);
}

//endregion Running one prebuilt arm
