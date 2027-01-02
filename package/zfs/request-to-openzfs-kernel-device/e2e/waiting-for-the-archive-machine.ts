// Waiting for the add-suite archive's machine to stand before any guest of the suite is made.
//
// What:  reads the listing of the backend the archive was asked on until the archive machine appears, or until the
//        archive build ended or its own build bound passed.
// Why first: five suites at Google at once made their guests first and then waited for their archive machines while
//        Google's processors were full; one held two finished guests for 27 minutes and ran no test. A suite that
//        waits for its archive must hold no guest.

import { setTimeout as delay, } from 'node:timers/promises';

import {
  hostCapture,
  machinesListedIn,
} from './host-commands.ts';
import type {
  GuestBackend,
} from './guest-backend.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region Constants

/**
 Milliseconds between two reads of the listing while the archive machine is being made.
 */
const ARCHIVE_MACHINE_POLL_MS = 3_000;

/**
 Milliseconds a read of the listing waits for its answer.
 */
const ARCHIVE_MACHINE_READ_MS = 60_000;

//endregion Constants

//region Waiting

/**
 Whether one listing row names the archive machine.

 @param listed - name a listing row gives

 @param machineName - name the archive machine was asked for

 @returns whether the row is this machine
 */
function isArchiveMachineName({
  listed,
  machineName,
}: {
  readonly listed: string;
  readonly machineName: string;
},): boolean {
  /**
   The listed name without the `mvm-` prefix a provider's listing keeps on some backends.
   */
  const unprefixed = listed.startsWith('mvm-',)
    ? listed.slice('mvm-'.length,)
    : listed;
  if ((unprefixed === machineName) || unprefixed.endsWith(`-${machineName}`,))
    return true;
  /**
   The restarted machine's name built only from the asked name: `<name>-e<hex>`
   (`package/mvm/cli/src/backend/run-commit/run-commit-name-words.ts:308-332`, `machineNameFor`).
   */
  const restartedPrefix = `${machineName}-e`;
  if (!unprefixed.startsWith(restartedPrefix,))
    return false;
  /**
   The suffix after `-e`, which is hexadecimal digits only in the produced name.
   */
  const suffix = unprefixed.slice(restartedPrefix.length,);
  if (suffix.length === 0)
    return false;
  for (let index = 0; index < suffix.length; index += 1) {
    if (!'0123456789abcdef'.includes(suffix.charAt(index,),))
      return false;
  }
  return true;
}

/**
 Resolves when the archive build settles.

 @param archiveBuild - the archive build promise
 */
async function whenArchiveBuildEnds(archiveBuild: Promise<unknown>,): Promise<void> {
  await archiveBuild;
}

/**
 Read the listing once, then wait a poll pause and read again until the archive machine stands or the wait ends.

 @param options - the run's options

 @param backend - the backend the archive build was asked on

 @param machineName - the name the archive machine was asked for

 @param archiveBuild - the archive build, which ends the wait when it finishes or fails

 @param ended - holder of whether the archive build already ended

 @param deadline - when the wait stops, in milliseconds since the epoch
 */
async function readArchiveListingUntilItShows({
  options,
  backend,
  machineName,
  archiveBuild,
  ended,
  deadline,
}: {
  readonly options: Options;
  readonly backend: GuestBackend;
  readonly machineName: string;
  readonly archiveBuild: Promise<unknown>;
  readonly ended: { yes: boolean };
  readonly deadline: number;
},): Promise<void> {
  if (ended.yes || (Date.now() >= deadline))
    return;
  try {
    /**
     The listing this read answered.
     */
    const listed = machinesListedIn(
      await hostCapture({
        options,
        command: 'mvm',
        args: [
          ...backend.mvmArgumentWords,
          'list',
        ],
        log: 'zfs-suite-archive-machine.log',
        timeoutMs: ARCHIVE_MACHINE_READ_MS,
      },),
    );
    if (listed.some(function isIt(row: { readonly name: string },): boolean {
      return isArchiveMachineName({
        listed: row.name,
        machineName,
      },);
    },))
      return;
  }
  catch (error: unknown) {
    console.error(`zfs add suite: could not read the listing while waiting for the archive machine: ${String(error,)}`,);
  }
  if (ended.yes)
    return;
  await Promise.race([
    delay(ARCHIVE_MACHINE_POLL_MS,),
    whenArchiveBuildEnds(archiveBuild,),
  ],);
  await readArchiveListingUntilItShows({
    options,
    backend,
    machineName,
    archiveBuild,
    ended,
    deadline,
  },);
}

/**
 Wait until the archive machine stands, or until the archive build ended, before any guest is made.

 @param options - the run's options

 @param machineName - the name the archive machine was asked for

 @param archiveBuild - the archive build, which ends the wait when it finishes or fails

 @param buildBoundMs - longest the archive build may take

 @example
 ```ts
 await waitForArchiveMachine({ options, machineName: 'suite-archive', archiveBuild, buildBoundMs });
 ```
 */
export async function waitForArchiveMachine({
  options,
  machineName,
  archiveBuild,
  buildBoundMs,
}: {
  readonly options: Options;
  readonly machineName: string;
  readonly archiveBuild: Promise<unknown>;
  readonly buildBoundMs: number;
},): Promise<void> {
  /**
   The backend the archive build was asked on.
   */
  const backend: GuestBackend = options.backend;
  /**
   When the wait stops, whatever the listing showed.
   */
  const deadline = Date.now() + buildBoundMs;
  /**
   Whether the archive build already ended, which ends the wait at once.
   */
  const ended = { yes: false, };
  void (async function watchArchiveBuild(): Promise<void> {
    await archiveBuild;
    ended.yes = true;
  })();
  await readArchiveListingUntilItShows({
    options,
    backend,
    machineName,
    archiveBuild,
    ended,
    deadline,
  },);
}

//endregion Waiting
