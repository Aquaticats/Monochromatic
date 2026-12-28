// Running one guest's share of the ZFS add suite and destroying that guest when the share ends or fails.
//
// What:  creates and prepares one guest, installs the pushed archive, runs its assigned tests under a no-progress
//        bound, runs the delegated account arm when this is its guest, tears down the pool, pulls the logs and destroys
//        the guest. A failed attempt destroys what it made, and only that guest is tried again.
// Why here: one guest's share is one unit with one owner; the orchestrator that starts several share promises and
//        gathers their logs stays in `running-the-add-suite-across-guests.ts`.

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
  StandingMachine,
} from './the-add-suite-standing-machines.ts';

//region Types

/**
 What the archive build answered: success, or why it failed, and any machine whose cleanup did not confirm gone.
 */
export type ArchiveOutcome = {
  readonly ok: boolean;
  readonly errorText: string;
  readonly mayStillStandMachine?: StandingMachine;
};

/**
 One guest share's name, position and role.
 */
export type GuestShare = {
  readonly name: string;
  readonly index: number;
  readonly runsAccount: boolean;
  readonly accountOnly: boolean;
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
 Run one guest's share, replacing the guest when its attempt fails before returning a log.

 @param options - the run's options

 @param share - this guest's name, position and role

 @param archivePromise - the shared archive build

 @param namesPromise - every test name the archive listed

 @param guestCount - how many suite guests the tests are shared over

 @param abortSignal - the suite's archive-failure signal, when one can stop the share

 @returns the guest's log or why it never returned one, plus timings

 @example
 ```ts
 await runOneGuestShare({ options, share, archivePromise, namesPromise, guestCount });
 ```
 */
export async function runOneGuestShare({
  options,
  share,
  archivePromise,
  namesPromise,
  guestCount,
  abortSignal,
}: {
  readonly options: Options;
  readonly share: GuestShare;
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly namesPromise: Promise<readonly string[]>;
  readonly guestCount: number;
  readonly abortSignal?: AbortSignal;
}): Promise<GuestShareResult> {
  /**
   Timing lines this guest's attempts record.
   */
  const timings: string[] = [];
  /**
   Machines this share's failed destroys left standing.
   */
  const standingMachines: StandingMachine[] = [];
  return await tryingOneGuestShare({
    options,
    share,
    archivePromise,
    namesPromise,
    guestCount,
    attempt: 1,
    timings,
    standingMachines,
    ...((abortSignal === undefined) ? {} : { abortSignal, }),
  },);
}

//endregion Running one share
