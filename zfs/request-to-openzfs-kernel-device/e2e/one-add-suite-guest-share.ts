// Running one guest's share of the ZFS add suite and destroying that guest when the share ends or fails.
//
// What:  creates and prepares one guest, installs the pushed archive, runs its assigned tests under a no-progress
//        bound, runs the delegated account arm when this is its guest, tears down the pool, pulls the logs and destroys
//        the guest. A failed attempt destroys what it made, and only that guest is tried again.
// Why here: one guest's share is one unit with one owner; the orchestrator that starts several share promises and
//        gathers their logs stays in `running-the-add-suite-across-guests.ts`.

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import type {
  AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  tryingOneGuestShare,
} from './trying-one-add-suite-guest-share.ts';
import type {
  PrecreatedGuest,
} from './prewarming-add-suite-guests.ts';
import type {
  StandingMachine,
} from './the-add-suite-standing-machines.ts';
import {
  shareLogFolderOf,
} from './the-add-suite-rented-shares.ts';

//region Types

/**
 What the archive build answered: success, or why it failed, and any machine whose cleanup did not confirm gone.
 */
export type ArchiveOutcome = {
  readonly ok: boolean;
  readonly errorText: string;
  readonly mayStillStandMachine?: StandingMachine;
  readonly noMachine?: boolean;
};

/**
 One guest share's name, plan position, module and assigned tests.
 */
export type GuestShare = {
  readonly name: string;
  readonly index: number;
  readonly module: string;
  readonly names: readonly string[];
  readonly runsAccount: boolean;
  readonly accountOnly: boolean;
  readonly joinedShare: boolean;
  readonly libraryShare: boolean;
};

/**
 What one guest's share answered.
 */
export type GuestShareResult = {
  readonly log: AddSuitePartLog;
  readonly accountText?: string;
  readonly timings: readonly string[];
  readonly standingMachines?: readonly StandingMachine[];
};

//endregion Types

//region Running one share

/**
 The per-share log text for a share that returned no log, naming every test it was given.

 @param names - tests this share was given

 @param reason - what kept the share from returning a log

 @returns nextest-shaped failure rows
 */
function failureRowsOf({
  names,
  reason,
}: {
  readonly names: readonly string[];
  readonly reason: string;
},): string {
  return `${names.map(function failedRow(name: string,): string {
    return `        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${name} (${reason})`;
  },)
    .join('\n',)}\n`;
}

/**
 Write every log folder one share's result belongs in.

 @param options - the run's options holding the log directory

 @param share - this guest's plan share

 @param name - the log file name under the share folder

 @param text - the log text
 */
async function writeShareLog({
  options,
  share,
  name,
  text,
}: {
  readonly options: Options;
  readonly share: GuestShare;
  readonly name: string;
  readonly text: string;
},): Promise<void> {
  /**
   The share folders the workflow's callers read: the plan index and, for the library share, its module artifact folder.
   */
  const folders: readonly string[] = [
    shareLogFolderOf({ index: share.index, }),
    ...(share.libraryShare ? ['suite-share-removal_lineage_arms',] : []),
  ];
  for (const folder of folders) {
    // oxlint-disable-next-line no-await-in-loop -- one log folder per write keeps each write atomic
    await mkdir(
      join(
        options.logDir,
        folder,
      ),
      { recursive: true, },
    );
    // oxlint-disable-next-line no-await-in-loop -- one log folder per write keeps each write atomic
    await writeFile(
      join(
        options.logDir,
        folder,
        name,
      ),
      text,
      { mode: 0o600, },
    );
  }
}

/**
 Run one guest's share, replacing the guest when its attempt fails before returning a log.

 @param options - the run's options

 @param share - this guest's name, plan share and role

 @param archivePromise - the shared archive build

 @param abortSignal - the suite's archive-failure signal, when one can stop the share

 @returns the guest's log or why it never returned one, plus timings

 @example
 ```ts
 await runOneGuestShare({ options, share, archivePromise });
 ```
 */
export async function runOneGuestShare({
  options,
  share,
  archivePromise,
  abortSignal,
  storedModuleDirectories,
  precreated,
}: {
  readonly options: Options;
  readonly share: GuestShare;
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly abortSignal?: AbortSignal;
  readonly storedModuleDirectories?: readonly string[];
  readonly precreated?: PrecreatedGuest;
}): Promise<GuestShareResult> {
  /**
   Timing lines this guest's attempts record.
   */
  const timings: string[] = [];
  /**
   Machines this share's failed destroys left standing.
   */
  const standingMachines: StandingMachine[] = [];
  /**
   This share's result after its attempts.
   */
  const result = await tryingOneGuestShare({
    options,
    share,
    archivePromise,
    attempt: 1,
    timings,
    standingMachines,
    ...((abortSignal === undefined) ? {} : { abortSignal, }),
    ...((storedModuleDirectories === undefined) ? {} : { storedModuleDirectories, }),
    ...((precreated === undefined) ? {} : { precreated, }),
  },);
  /**
   The failure rows for a share whose final attempt returned no log.
   */
  const failureText = failureRowsOf({
    names: share.names,
    reason: result.log
      .failureReason
      ?? 'no log came back',
  },);
  /**
   This share's own log text: the account log when it ran that arm, otherwise its suite log or failure rows.
   */
  const shareLogText = share.accountOnly
    ? (result.accountText ?? failureText)
    : (result.log
      .text
      ?? failureText);
  await writeShareLog({
    options,
    share,
    name: 'step10-suite.log',
    text: shareLogText,
  },);
  if (share.accountOnly) {
    await writeShareLog({
      options,
      share,
      name: 'step10-account.log',
      text: shareLogText,
    },);
  }
  return result;
}

//endregion Running one share
