// Running one guest's share of the ZFS add suite and destroying that guest when the share ends or fails.
//
// What:  creates and prepares one guest, installs the pushed archive, runs its assigned tests under a no-progress
//        bound, runs the delegated account arm when this is its guest, tears down the pool, pulls the logs and destroys
//        the guest. A failed attempt destroys what it made, and only that guest is tried again.
// Why here: one guest's share is one unit with one owner; the orchestrator that starts several share promises and
//        gathers their logs stays in `running-the-add-suite-across-guests.ts`.

import {
  mkdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  createTheGuestAsAProgram,
  destroyTheGuestAsAProgram,
} from './running-the-recipe-create-and-destroy-steps.ts';
import {
  prepare,
} from './preparing-the-guest.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import {
  PREPARE_FOR_PREBUILT_TESTS,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  step10Environment,
} from './the-step-10-arm-paths.ts';
import {
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import {
  addSuiteFiltersetOf,
  type AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import {
  assignedNamesOf,
  destroyAfterFailedAttempt,
  endOfASuiteGuest,
  failureResultOf,
} from './the-add-suite-guest-share-helpers.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  runAccountArm,
  runSuiteShare,
} from './pulling-an-add-suite-guest-log.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  failureTextWithStandingMachines,
  type StandingMachine,
} from './the-add-suite-standing-machines.ts';
import {
  installZfsAddTestsBuild,
} from './what-the-add-tests-build-installs.ts';
import {
  worktreeAddModuleStep,
} from './which-loaded-module-a-worktree-add-checks.ts';

//region Constants

/**
 How many times one guest's share is tried when its guest disappears or its transport fails.
 The first try plus two replacements covers a provider taking a guest back during create, prepare or the suite.
 */
const GUEST_SHARE_ATTEMPTS = 3;

//endregion Constants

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
 Refuse to go on with a guest step when the archive can no longer come.

 @param signal - the suite's archive-failure signal
 */
function refuseAfterArchiveFailed(signal?: AbortSignal,): void {
  if (signal?.aborted === true)
    throw new Error(String(signal.reason ?? 'the add suite archive cannot come any more',),);
}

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
 One attempt to run and destroy this guest.

 @param options - the run's options

 @param share - this guest's name, position and role

 @param archivePromise - the shared archive build

 @param namesPromise - every test name the archive listed

 @param guestCount - how many suite guests the tests are shared over

 @param attempt - which attempt this is, starting at one

 @param timings - timing lines the run records

 @param standingMachines - machines this share's failed destroys left standing, appended to

 @param abortSignal - the suite's archive-failure signal, when one can stop the share

 @returns this guest's result
 */
async function attemptGuestShare({
  options,
  share,
  archivePromise,
  namesPromise,
  guestCount,
  attempt,
  timings,
  standingMachines,
  abortSignal,
}: {
  readonly options: Options;
  readonly share: GuestShare;
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly namesPromise: Promise<readonly string[]>;
  readonly guestCount: number;
  readonly attempt: number;
  readonly timings: string[];
  readonly standingMachines: StandingMachine[];
  readonly abortSignal?: AbortSignal;
}): Promise<GuestShareResult> {
  /**
   This attempt's own log folder, so an earlier attempt's logs are kept.
   */
  const attemptFolder = join(
    options.logDir,
    'guests',
    share.name,
    `attempt-${attempt}`,
  );
  await mkdir(
    attemptFolder,
    { recursive: true, },
  );
  /**
   The options every guest step of this attempt reads, including the prebuilt archive directory.
   */
  const guestOptions: Options = {
    ...options,
    ...endOfASuiteGuest({ options: { ...options, name: share.name, }, },),
    step: PREPARE_FOR_PREBUILT_TESTS,
    name: share.name,
    logDir: attemptFolder,
    addTestsBuildDir: options.addTestsBuildDir ?? join(
      options.logDir,
      'add-tests-build',
    ),
  };
  /**
   Whether this attempt made a machine that must be destroyed however it ends.
   */
  const machineState = { mayExist: false, };
  try {
    refuseAfterArchiveFailed(abortSignal,);
    /**
     When this guest's create started.
     */
    const createStart = Date.now();
    await createTheGuestAsAProgram({ options: guestOptions, },);
    machineState.mayExist = true;
    timings.push(`${share.name} attempt ${attempt} create ${String(secondsSince(createStart,),)} s`,);
    refuseAfterArchiveFailed(abortSignal,);
    /**
     When this guest's prepare started.
     */
    const prepareStart = Date.now();
    await prepare({
      options: guestOptions,
      guest,
      guestCapture,
    },);
    timings.push(`${share.name} attempt ${attempt} prepare ${String(secondsSince(prepareStart,),)} s`,);
    refuseAfterArchiveFailed(abortSignal,);
    /**
     When this guest's pool setup started.
     */
    const poolStart = Date.now();
    await step10Pool({
      options: guestOptions,
      guest,
    },);
    timings.push(`${share.name} attempt ${attempt} pool ${String(secondsSince(poolStart,),)} s`,);
    /**
     What the shared archive build answered.
     */
    const archiveOutcome = await archivePromise;
    if (!archiveOutcome.ok)
      throw new Error(archiveOutcome.errorText,);
    refuseAfterArchiveFailed(abortSignal,);
    /**
     This guest's assigned test names.
     */
    const assignedNames = await assignedNamesOf({
      namesPromise,
      guestCount,
      share,
    },);
    await installZfsAddTestsBuild({
      options: guestOptions,
      guest,
      guestCapture,
    },);
    await guest({
      options: guestOptions,
      script: worktreeAddModuleStep({ options: guestOptions, },)
        .join('\n',),
      log: 'step10-module.log',
      timeout: RECORD_TIMEOUT_MS,
    },);
    /**
     This guest's suite log text and whether its bound cut it off.
     */
    const suiteOutcome = share.accountOnly
      ? {
        text: '',
        cutOff: false,
      }
      : await runSuiteShare({
        guestOptions,
        filterset: addSuiteFiltersetOf(assignedNames,),
        assignedNames,
        timings,
      },);
    /**
     This guest's delegated account log, when it runs that arm.
     */
    const accountText = share.runsAccount
      ? await runAccountArm({
        guestOptions,
        timings,
      },)
      : undefined;
    /**
     When this guest's teardown started.
     */
    const teardownStart = Date.now();
    await step10Teardown({
      options: guestOptions,
      guest,
    },);
    timings.push(`${share.name} attempt ${attempt} teardown ${String(secondsSince(teardownStart,),)} s`,);
    /**
     When this guest's destroy started.
     */
    const destroyStart = Date.now();
    try {
      await destroyTheGuestAsAProgram({ options: guestOptions, },);
      machineState.mayExist = false;
      timings.push(`${share.name} attempt ${attempt} destroy ${String(secondsSince(destroyStart,),)} s`,);
    }
    catch (destroyFailure: unknown) {
      /**
       What this guest's destroy failed with, after its tests were done and its log was here.
       */
      const destroyWords = String(destroyFailure,);
      standingMachines.push({
        name: share.name,
        backendKind: guestOptions.backend.kind,
      },);
      console.error(`zfs add suite: destroying '${share.name}' after its share ended did not confirm it gone: ${destroyWords}`,);
    }
    return {
      log: {
        label: share.name,
        assignedNames,
        text: suiteOutcome.text,
        ...(suiteOutcome.cutOff ? { cutOff: true, } : {}),
      },
      ...((accountText === undefined) ? {} : { accountText, }),
      timings,
      ...((standingMachines.length === 0) ? {} : { standingMachines, }),
    };
  }
  catch (error) {
    /**
     What failed this attempt, in its own words.
     */
    const failureText = String(error,);
    /**
     What destroying this attempt's guest after its failure failed with, or empty text when it was destroyed.
     */
    const destroyFailureText = machineState.mayExist
      ? await destroyAfterFailedAttempt({
        options,
        guestOptions,
        share,
        timings,
        standingMachines,
      },)
      : '';
    /**
     The failure words including a destroy failure when the guest could not be destroyed.
     */
    const message = (destroyFailureText === '')
      ? failureText
      : `${failureText}; destroying the guest also failed: ${destroyFailureText}`;
    /**
     The failure words with every standing machine and its ending command appended.
     */
    const failureMessage = failureTextWithStandingMachines({
      message,
      machines: standingMachines,
    },);
    if ((destroyFailureText !== '') || (abortSignal?.aborted === true)) {
      /**
       The share result for the guest whose destroy left a machine standing or whose archive stopped the suite.
       */
      const failedShare = await failureResultOf({
        share,
        namesPromise,
        guestCount,
        failureReason: failureMessage,
        standingMachines,
      },);
      return {
        ...failedShare,
        timings,
      };
    }
    /**
     What the shared archive build answered, so an archive failure is not retried as a guest fault.
     */
    const archiveOutcome = await archivePromise;
    if (!archiveOutcome.ok) {
      /**
       The failed share result for this guest.
       */
      const failedShare = await failureResultOf({
        share,
        namesPromise,
        guestCount,
        failureReason: failureMessage,
        standingMachines,
      },);
      return {
        ...failedShare,
        timings,
      };
    }
    if (attempt >= GUEST_SHARE_ATTEMPTS) {
      /**
       The final failed share result for this guest.
       */
      const failedShare = await failureResultOf({
        share,
        namesPromise,
        guestCount,
        failureReason: failureMessage,
        standingMachines,
      },);
      return {
        ...failedShare,
        timings,
      };
    }
    console.error(`zfs add suite: '${share.name}' attempt ${attempt} failed: ${failureText}; replacing the guest and running its share again`,);
    return await attemptGuestShare({
      options,
      share,
      archivePromise,
      namesPromise,
      guestCount,
      attempt: attempt + 1,
      timings,
      standingMachines,
      ...((abortSignal === undefined) ? {} : { abortSignal, }),
    },);
  }
}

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
  return await attemptGuestShare({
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
