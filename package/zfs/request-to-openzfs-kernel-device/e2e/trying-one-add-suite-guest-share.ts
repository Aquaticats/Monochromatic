// One attempt to run and destroy one guest's share of the ZFS add suite.

import {
  mkdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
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
  OPENZFS_PREFIX,
  PREPARE_FOR_PREBUILT_TESTS,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import {
  addSuiteFiltersetOf,
} from './the-add-suite-split-across-guests.ts';
import {
  endOfASuiteGuest,
  failureResultOf,
  failureWordsOfAttempt,
  machineStillListedAfterDestroy,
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
import type {
  StandingMachine,
} from './the-add-suite-standing-machines.ts';
import {
  installZfsAddTestsBuild,
} from './what-the-add-tests-build-installs.ts';
import {
  worktreeAddModuleStep,
} from './which-loaded-module-a-worktree-add-checks.ts';
import {
  joinedModuleEnvironmentWords,
} from './the-step-10-arm-paths.ts';
import {
  prepareJoinedModuleFixturesOnGuest,
  primeJoinedModuleOnThisMachine,
} from './preparing-a-joined-module-on-this-machine.ts';
import type {
  ArchiveOutcome,
  GuestShare,
  GuestShareResult,
} from './one-add-suite-guest-share.ts';
import {
  makeOrUseAttemptGuest,
} from './making-or-using-a-prewarmed-guest.ts';
import {
  refuseAfterArchiveFailed,
  type PrecreatedGuest,
} from './prewarming-add-suite-guests.ts';

//region Constants

/**
 How many times one guest's share is tried when its guest disappears or its transport fails.
 The first try plus two replacements covers a provider taking a guest back during create, prepare or the suite.
 */
const GUEST_SHARE_ATTEMPTS = 3;

//endregion Constants

//region One attempt

/**
 One attempt to run and destroy this guest.

 @param options - the run's options

 @param share - this guest's name, plan share and role

 @param archivePromise - the shared archive build

 @param attempt - which attempt this is, starting at one

 @param timings - timing lines the run records

 @param standingMachines - machines this share's failed destroys left standing, appended to

 @param abortSignal - the suite's archive-failure signal, when one can stop the share

 @returns this guest's result

 @example
 ```ts
 await tryingOneGuestShare({ options, share, archivePromise, attempt: 1, timings, standingMachines });
 ```
 */
export async function tryingOneGuestShare({
  options,
  share,
  archivePromise,
  attempt,
  timings,
  standingMachines,
  abortSignal,
  storedModuleDirectories,
  precreated,
}: {
  readonly options: Options;
  readonly share: GuestShare;
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly attempt: number;
  readonly timings: string[];
  readonly standingMachines: StandingMachine[];
  readonly abortSignal?: AbortSignal;
  readonly storedModuleDirectories?: readonly string[];
  readonly precreated?: PrecreatedGuest;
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
    ...endOfASuiteGuest({
      options: {
        ...options,
        name: share.name,
      },
    },),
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
    await makeOrUseAttemptGuest({
      guestOptions,
      shareName: share.name,
      attempt,
      timings,
      machineState,
      ...((precreated === undefined) ? {} : { precreated, }),
    },);
    refuseAfterArchiveFailed(abortSignal,);
    /**
     When this guest's prepare started.
     */
    const prepareStart = Date.now();
    await prepare({
      options: guestOptions,
      guest,
      guestCapture,
      ...((storedModuleDirectories === undefined) ? {} : { storedModuleDirectories, }),
    },);
    timings.push(`${share.name} attempt ${attempt} prepare ${String(secondsSince(prepareStart,),)} s`,);
    refuseAfterArchiveFailed(abortSignal,);
    if (share.joinedShare) {
      await prepareJoinedModuleFixturesOnGuest({
        options: guestOptions,
        module: share.module,
      },);
    }
    else {
      /**
       When this guest's pool setup started.
       */
      const poolStart = Date.now();
      await step10Pool({
        options: guestOptions,
        guest,
      },);
      timings.push(`${share.name} attempt ${attempt} pool ${String(secondsSince(poolStart,),)} s`,);
    }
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
    const assignedNames = share.names;
    await installZfsAddTestsBuild({
      options: guestOptions,
      guest,
      guestCapture,
    },);
    await (share.joinedShare
      ? primeJoinedModuleOnThisMachine({
        options: guestOptions,
        module: share.module,
      },)
      : guest({
        options: guestOptions,
        script: worktreeAddModuleStep({ options: guestOptions, },)
          .join('\n',),
        log: 'step10-module.log',
        timeout: RECORD_TIMEOUT_MS,
      },));
    /**
     The environment this joined module's tests read, or absent for the add family and the account arm.
     */
    const environment = share.joinedShare
      ? joinedModuleEnvironmentWords({
        module: share.module,
        hostname: guestOptions.backend
          .hostnameOf(guestOptions.name,),
        sbin: `${OPENZFS_PREFIX}/sbin`,
      },)
        .join(' ',)
      : undefined;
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
        ...((environment === undefined) ? {} : { environment, }),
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
      /**
       Whether the backend still lists this guest, reading the listing once.
       */
      const { stands, unreadableWords, } = await machineStillListedAfterDestroy({ guestOptions, },);
      if (stands) {
        /**
         The backend kind the standing machine was made on.
         */
        const { kind: backendKind, } = guestOptions.backend;
        standingMachines.push({
          name: share.name,
          backendKind,
        },);
        const listingWords = (unreadableWords === '')
          ? ''
          : `; its backend listing could not be read, so the machine counts as standing: ${unreadableWords}`;
        console.error(`zfs add suite: destroying '${share.name}' after its share ended did not confirm it gone: ${destroyWords}${listingWords}`,);
      }
      else {
        machineState.mayExist = false;
        timings.push(`${share.name} attempt ${attempt} destroy ${String(secondsSince(destroyStart,),)} s`,);
      }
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
     The failure words, including a failed destroy, and whether the destroy failed.
     */
    const {
      failureMessage,
      destroyFailureText,
    } = await failureWordsOfAttempt({
      error,
      machineState,
      options,
      guestOptions,
      share,
      timings,
      standingMachines,
    },);
    if ((destroyFailureText !== '') || (abortSignal?.aborted === true)) {
      /**
       The share result for the guest whose destroy left a machine standing or whose archive stopped the suite.
       */
      const failedShare = failureResultOf({
        share,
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
      const failedShare = failureResultOf({
        share,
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
      const failedShare = failureResultOf({
        share,
        failureReason: failureMessage,
        standingMachines,
      },);
      return {
        ...failedShare,
        timings,
      };
    }
    console.error(`zfs add suite: '${share.name}' attempt ${attempt} failed: ${failureText}; replacing the guest and running its share again`,);
    return await tryingOneGuestShare({
      options,
      share,
      archivePromise,
      attempt: attempt + 1,
      timings,
      standingMachines,
      ...((abortSignal === undefined) ? {} : { abortSignal, }),
      ...((storedModuleDirectories === undefined) ? {} : { storedModuleDirectories, }),
    },);
  }
}

//endregion One attempt
