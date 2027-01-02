// Assigning one guest's tests, forming its failure result and destroying it after a failed attempt.

import {
  hostCapture,
  machinesListedIn,
} from './host-commands.ts';
import {
  destroyTheGuestAsAProgram,
} from './running-the-recipe-create-and-destroy-steps.ts';
import {
  failureTextWithStandingMachines,
  type StandingMachine,
} from './the-add-suite-standing-machines.ts';
import {
  ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  PREPARE_BUILD_TIMEOUT_MS,
  PREPARE_PACKAGES_TIMEOUT_MS,
  PREPARE_TOOLCHAIN_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  GUEST_BACKENDS,
  type GuestBackend,
} from './guest-backend.ts';
import type {
  GuestShare,
  GuestShareResult,
} from './one-add-suite-guest-share.ts';

//region Constants

/**
 Milliseconds in one second, for the machine's end written in seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The longest a suite guest has work, as `mvm create --delete-after` takes it: every bound its own steps already have,
 one after the other, with the wait for the archive between them.
 */
const LONGEST_WORK_OF_A_SUITE_GUEST: string = `${
  Math.ceil(
    (PREPARE_PACKAGES_TIMEOUT_MS
      + PREPARE_BUILD_TIMEOUT_MS
      + PREPARE_TOOLCHAIN_TIMEOUT_MS
      + ZFS_ADD_TESTS_RUN_COMMIT_TIMEOUT_MS
      + SUITE_TIMEOUT_MS)
      / MILLISECONDS_PER_SECOND,
  )
}s`;

//endregion Constants

//region Guest-share helpers

/**
 The backend one share of a suite is made on.

 A named backend is used as it is. Under `auto` the delegated account share is made at Google Cloud, because Beam's
 kernel does not let an ordinary account read `/sys/kernel/btf/zfs`; every other share keeps `auto`.

 @param options - the run's options, whose `name` is this share's name

 @returns the backend this share is made on

 @example
 ```ts
 backendForShareOf({ options }).kind; // 'auto'
 ```
 */
export function backendForShareOf({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'name'>;
},): GuestBackend {
  if ((options.backend
    .kind
    === 'auto')
    && options.name
      .endsWith('-account',))
    return GUEST_BACKENDS.gcloud;
  return options.backend;
}

/**
 The options one suite guest is given: the backend it is made on and the provider's own end when it has one.

 @param options - the run's options, whose `name` is this share's name

 @returns this share's backend and the provider's own end

 @example
 ```ts
 endOfASuiteGuest({ options }); // { backend: GUEST_BACKENDS.gcloud, deleteAfter: '9000s' }
 ```
 
 @example
 ```ts
 backendForShareOf({ options }).kind; // 'auto'
 ```
 */
export function endOfASuiteGuest({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'deleteAfter' | 'name'>;
},): Pick<Options, 'backend' | 'deleteAfter'> {
  /**
   The backend this share is made on.
   */
  const backend = backendForShareOf({ options, },);
  /**
   The caller's own time.
   */
  const { deleteAfter, } = options;
  if (deleteAfter !== undefined)
    return {
      backend,
      deleteAfter,
    };
  return (backend.kind === 'gcloud')
    ? {
      backend,
      deleteAfter: LONGEST_WORK_OF_A_SUITE_GUEST,
    }
    : { backend, };
}

/**
 A failed share result, carrying the tests assigned to this guest.

 @param share - this guest's plan share

 @param failureReason - what kept the share from returning a log

 @param standingMachines - machines this share's failed destroys left standing

 @returns the failure result

 @example
 ```ts
 await failureResultOf({ share, failureReason: 'guest gone', standingMachines: [] });
 ```
 */
export function failureResultOf({
  share,
  failureReason,
  standingMachines,
}: {
  readonly share: GuestShare;
  readonly failureReason: string;
  readonly standingMachines: readonly StandingMachine[];
},): GuestShareResult {
  return {
    log: {
      label: share.name,
      assignedNames: share.names,
      failureReason,
    },
    timings: [],
    ...((standingMachines.length === 0) ? {} : { standingMachines, }),
  };
}

/**
 Whether the backend still lists this guest after its destroy failed, reading the listing once.

 A guest the provider took back has no machine under its name, so failing to end it ends nothing: the guest is gone.

 @param guestOptions - options for the guest whose destroy failed

 @returns whether the machine stands, with the listing failure's words when the listing could not be read

 @example
 ```ts
 await machineStillListedAfterDestroy({ guestOptions, });
 ```
 */
export async function machineStillListedAfterDestroy({
  guestOptions,
}: {
  readonly guestOptions: Options;
},): Promise<{
  readonly stands: boolean;
  readonly unreadableWords: string;
}> {
  try {
    /**
     The machines the backend listed.
     */
    const listed = machinesListedIn(
      await hostCapture({
        options: guestOptions,
        command: 'mvm',
        args: [
          ...guestOptions.backend
            .mvmArgumentWords,
          'list',
        ],
        log: 'mvm-list-after-failed-destroy.log',
      },),
    );
    return {
      stands: listed.some(function sameName(machine: { readonly name: string }): boolean {
        return machine.name === guestOptions.name;
      },),
      unreadableWords: '',
    };
  }
  catch (listingFailure) {
    return {
      stands: true,
      unreadableWords: String(listingFailure,),
    };
  }
}

/**
 Destroy the guest on the success path, naming a machine that remains standing.

 @param guestOptions - options for the guest whose share ended, naming it

 @param standingMachines - machines whose destroys left them standing, appended to

 @param destroyFailure - what this guest's destroy failed with

 @returns whether a machine that stands was left, reading the backing list once

 @example
 ```ts
 machineStandsAfterEndedShare({ guestOptions, standingMachines, destroyFailure, });
 ```
 */
export async function machineStandsAfterEndedShare({
  guestOptions,
  standingMachines,
  destroyFailure,
}: {
  readonly guestOptions: Options;
  readonly standingMachines: StandingMachine[];
  readonly destroyFailure: unknown;
},): Promise<boolean> {
  /**
   What this guest's destroy failed with, after its tests were done and its log was here.
   */
  const destroyWords = String(destroyFailure,);
  /**
   Whether the backend still lists this guest, reading the listing once.
   */
  const {
    stands,
    unreadableWords,
  } = await machineStillListedAfterDestroy({ guestOptions, },);
  if (!stands) {
    return false;
  }
  /**
   The backend kind the standing machine was made on.
   */
  const { kind: backendKind, } = guestOptions.backend;
  standingMachines.push({
    name: guestOptions.name,
    backendKind,
  },);
  /**
   The words telling an unreadable listing apart from a machine that stood.
   */
  const listingWords = (unreadableWords === '')
    ? ''
    : `; its backend listing could not be read, so the machine counts as standing: ${unreadableWords}`;
  console.error(`zfs add suite: destroying '${guestOptions.name}' after its share ended did not confirm it gone: ${destroyWords}${listingWords}`,);
  return true;
}

/**
 Destroy the guest after a failed attempt, naming a machine that remains standing.

 @param guestOptions - options for the failed attempt's guest step

 @param share - this guest's name and position

 @param timings - timing lines the run records

 @param standingMachines - machines this share's failed destroys left standing, appended to

 @returns the destroy failure's own words, or empty text when the guest was destroyed

 @example
 ```ts
 await destroyAfterFailedAttempt({ options, guestOptions, share, timings, standingMachines });
 ```
 */
export async function destroyAfterFailedAttempt({
  guestOptions,
  share,
  timings,
  standingMachines,
}: {
  readonly options: Options;
  readonly guestOptions: Options;
  readonly share: GuestShare;
  readonly timings: string[];
  readonly standingMachines: StandingMachine[];
}): Promise<string> {
  try {
    await destroyTheGuestAsAProgram({ options: guestOptions, },);
    timings.push(`${share.name} destroy after failure ok`,);
    return '';
  }
  catch (destroyFailure) {
    /**
     What the destroy child said about the remaining machine.
     */
    const words = String(destroyFailure,);
    /**
     Whether the backend still lists this guest, reading the listing once.
     */
    const {
      stands,
      unreadableWords,
    } = await machineStillListedAfterDestroy({ guestOptions, },);
    if (!stands) {
      timings.push(`${share.name} destroy after failure: the backend lists no machine of that name`,);
      return '';
    }
    /**
     The backend kind the standing machine was made on.
     */
    const { kind: backendKind, } = guestOptions.backend;
    standingMachines.push({
      name: share.name,
      backendKind,
    },);
    /**
     The words telling an unreadable listing apart from a machine that stood.
     */
    const listingWords = (unreadableWords === '')
      ? ''
      : `; its backend listing could not be read, so the machine counts as standing: ${unreadableWords}`;
    console.error(`zfs add suite: destroying '${share.name}' after a failed attempt also failed: ${words}${listingWords}`,);
    return `${words}${listingWords}`;
  }
}

/**
 Form one failed attempt's words, destroying its guest and appending every standing machine.

 @param error - what failed the attempt

 @param machineState - whether the attempt made a machine that must be destroyed

 @param options - run options for the destroy step

 @param guestOptions - guest options for the destroy step

 @param share - this guest's share

 @param timings - timing lines the run records

 @param standingMachines - machines whose destroys left them standing, appended to

 @returns the failure words with standing machines and their ending commands, and the destroy failure text

 @example
 ```ts
 await failureWordsOfAttempt({ error, machineState, options, guestOptions, share, timings, standingMachines });
 ```
 */
export async function failureWordsOfAttempt({
  error,
  machineState,
  options,
  guestOptions,
  share,
  timings,
  standingMachines,
}: {
  readonly error: unknown;
  readonly machineState: { readonly mayExist: boolean };
  readonly options: Options;
  readonly guestOptions: Options;
  readonly share: GuestShare;
  readonly timings: string[];
  readonly standingMachines: StandingMachine[];
},): Promise<{
  readonly failureMessage: string;
  readonly destroyFailureText: string;
}> {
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
  return {
    failureMessage: failureTextWithStandingMachines({
      message,
      machines: standingMachines,
    },),
    destroyFailureText,
  };
}

//endregion Guest-share helpers
