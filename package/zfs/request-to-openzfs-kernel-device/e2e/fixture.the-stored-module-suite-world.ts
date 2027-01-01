// The stored-module scenarios' stand-in world values, cache writer and call readers.
//
// What:  holds the kernel and OpenZFS releases the stored-module claims use, writes a caller cache folder with one
//        module tar and info file, and reads which guest pushes and exec scripts a stand-in suite run made.
// Why here: the claims file stays under the code line budget and reads as claims about the suite, not stand-in setup.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import type {
  SuiteWorldAnswer,
} from './fixture.the-rented-add-suite-world.ts';
import {
  OPENZFS_RELEASE,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './the-guest-and-openzfs-paths.ts';
import {
  ZFS_MODULE_ARCHIVE_FILE_NAME,
  ZFS_MODULE_INFO_FILE_NAME,
  moduleInfoText,
// oxlint-disable-next-line test-import/require-eventual-artifact -- why: this fixture runs the recipe's own source with node as the recipe does, not an artifact test; the recipe module is shared source
} from './storing-the-openzfs-module-of-a-rented-guest.ts';

//region Constants

/**
 The kernel release the stand-in `uname --kernel-release` answers with.
 */
export const STAND_IN_KERNEL = '6.8.0-147-generic';

/**
 Another kernel release a scenario makes a guest boot.
 */
export const OTHER_KERNEL = '7.0.0-1022-gcp';

/**
 The reason one scenario's stand-in archive module build failed.
 */
export const FAILED_BUILD_REASON = 'the archive build machine ran out of disk';

/**
 The OpenZFS release another scenario's caller cache holds.
 */
export const OTHER_OPENZFS_RELEASE = '2.4.4-2';

/**
 The OpenZFS release this recipe pins, re-exported so the claims read one value.
 */
export const PINNED_OPENZFS_RELEASE: string = OPENZFS_RELEASE;

/**
 The stored module tar's file name, re-exported for the claims' text checks.
 */
export const STORED_MODULE_ARCHIVE_FILE_NAME: string = ZFS_MODULE_ARCHIVE_FILE_NAME;

/**
 The stored module info file's name, re-exported for the claims' text checks.
 */
export const STORED_MODULE_INFO_NAME: string = ZFS_MODULE_INFO_FILE_NAME;

//endregion Constants

//region Reading the stand-in calls

/**
 The calls that pushed the stored module tar into a guest.

 @param calls - every stand-in call of one suite run

 @returns the push calls for the module tar

 @example
 ```ts
 modulePushCalls(run.calls);
 ```
 */
export function modulePushCalls(calls: readonly string[],): readonly string[] {
  return calls.filter(function pushesModule(call: string,): boolean {
    return call.includes(' push ',)
      && call.includes(ZFS_MODULE_ARCHIVE_FILE_NAME,);
  },);
}

/**
 The calls that ran a guest's module preparation script, the one that logs `zfs prepare:`.

 @param calls - every stand-in call of one suite run

 @returns the `mvm exec` calls for the module preparation scripts

 @example
 ```ts
guestExecCalls(run.calls);
 ```
 */
export function guestExecCalls(calls: readonly string[],): readonly string[] {
  return calls.filter(function preparesInGuest(call: string,): boolean {
    return call.includes(' exec ',)
      && call.includes('zfs-build.log',);
  },);
}

//endregion Reading the stand-in calls

//region The caller cache folder

/**
 Write a caller cache folder holding one stored module tar and info.

 @param folder - cache folder to write

 @param info - the info facts to write

 @returns the folder path

 @example
 ```ts
 await cacheWithModule({ folder: '/work/cache', info: { ok: true, kernelRelease: STAND_IN_KERNEL, openZfsRelease: OPENZFS_RELEASE, btfMode: 'real', reason: '' } });
 ```
 */
export async function cacheWithModule({
  folder,
  info,
}: {
  readonly folder: string;
  readonly info: Parameters<typeof moduleInfoText>[0];
},): Promise<string> {
  await mkdir(
    folder,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        folder,
        ZFS_MODULE_INFO_FILE_NAME,
      ),
      moduleInfoText(info,),
    ),
    writeFile(
      join(
        folder,
        ZFS_MODULE_ARCHIVE_FILE_NAME,
      ),
      'stand-in stored module tar\n',
    ),
  ],);
  return folder;
}

//endregion The caller cache folder

//region Reading the guest scripts

/**
 Whether every guest exec script of one run carries a text.

 @param answer - the stand-in suite run

 @param text - the text every guest script must hold

 @returns whether every guest script holds it

 @example
 ```ts
 everyGuestScriptHolds({ answer: run, text: 'stored_module_used=yes' });
 ```
 */
export function everyGuestScriptHolds({
  answer,
  text,
}: {
  readonly answer: SuiteWorldAnswer;
  readonly text: string;
},): boolean {
  /**
   The guest exec calls that prepare a module.
   */
  const scripts = guestExecCalls(answer.calls,);
  return (scripts.length > 0)
    && scripts.every(function holdsText(call: string,): boolean {
      return call.includes(text,);
    },);
}

/**
 Whether no guest exec script of one run carries a text.

 @param answer - the stand-in suite run

 @param text - the text no guest script may hold

 @returns whether no guest script holds it

 @example
 ```ts
 noGuestScriptHolds({ answer: run, text: 'stored_module_used' });
 ```
 */
export function noGuestScriptHolds({
  answer,
  text,
}: {
  readonly answer: SuiteWorldAnswer;
  readonly text: string;
},): boolean {
  return guestExecCalls(answer.calls,)
    .every(function lacksText(call: string,): boolean {
      return !call.includes(text,);
    },);
}

/**
 Whether every guest exec script holds a reason for compiling its own module.

 @param answer - the stand-in suite run

 @param reason - the reason text every guest script must hold

 @returns whether every guest script says it builds its own and why

 @example
 ```ts
 everyGuestBuildsWithReason({ answer: run, reason: 'was built for kernel 6.8.0-147-generic, not 7.0.0-1022-gcp' });
 ```
 */
export function everyGuestBuildsWithReason({
  answer,
  reason,
}: {
  readonly answer: SuiteWorldAnswer;
  readonly reason: string;
},): boolean {
  return everyGuestScriptHolds({
    answer,
    text: `building OpenZFS ${OPENZFS_RELEASE} in the guest`,
  },)
    && everyGuestScriptHolds({
      answer,
      text: reason,
    },);
}

//endregion Reading the guest scripts
