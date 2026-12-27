// Assigning one guest's tests, forming its failure result and destroying it after a failed attempt.

import {
  destroyTheGuestAsAProgram,
} from './running-the-recipe-create-and-destroy-steps.ts';
import {
  partitionAddSuiteTests,
} from './the-add-suite-split-across-guests.ts';
import type {
  StandingMachine,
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
 The option that has the provider delete a suite guest whatever happens here, or none where it has no such setting.
 A run that is killed destroys no guest: three machines of one stood idle for an hour on 2026-12-26.

 @param options - the run's options

 @returns the caller's own time, else the longest work of a suite guest at Google Cloud

 @example
 ```ts
 endOfASuiteGuest({ options }); // { deleteAfter: '9000s' }
 ```
 */
export function backendForShareOf({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'backends' | 'name'>;
},): GuestBackend {
  /**
   Every backend the run named, or the one it resolved when a caller built options without a list.
   */
  const named = (options.backends === undefined || options.backends.length === 0) ? [options.backend,] : options.backends;
  /**
   Whether this share runs the delegated account arm, which Beam cannot run.
   */
  const accountShare = options.name.endsWith('-account',);
  /**
   Backends this share may be made on: Beam's kernel does not let an account read `/sys/kernel/btf/zfs`.
   */
  const usable = named.filter(function canRunThisShare(backend: GuestBackend,): boolean {
    return (!accountShare) || ((backend.kind !== 'beam') && (backend.kind !== 'auto'));
  },);
  if (usable.length === 0) {
    throw new Error(
      "the delegated account share cannot run at Beam: Beam's kernel does not let an ordinary account read /sys/kernel/btf/zfs, so name another backend beside beam",
    );
  }
  if (accountShare && named.every(function isAuto(backend: GuestBackend,): boolean {
    return backend.kind === 'auto';
  },))
    return GUEST_BACKENDS.gcloud;
  /**
   One-based position this share's name carries, or one when it carries none.
   */
  const partNumber = Number(/-part-(\d+)$/.exec(options.name,)?.[1] ?? '1',);
  const chosen = usable[(partNumber - 1) % usable.length];
  if (chosen === undefined)
    throw new Error(`no backend among the run\'s named backends can take share '${options.name}'`,);
  return chosen;
}

/**
 The options one suite guest is given: the backend it is made on, and the provider's own end when it has one.

 @param options - the run's options, whose `name` is this share's name

 @returns this share's backend and the provider's own end

 @example
 ```ts
 endOfASuiteGuest({ options }); // { backend: GUEST_BACKENDS.gcloud, deleteAfter: '9000s' }
 ```
 */
export function endOfASuiteGuest({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'backends' | 'deleteAfter' | 'name'>;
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
 This guest's assigned test names, or none for the account-only guest.

 @param namesPromise - every test name the archive listed

 @param guestCount - how many suite guests the tests are shared over

 @param share - this guest's position and role

 @returns the full test names assigned to this guest

 @example
 ```ts
 await assignedNamesOf({ namesPromise, guestCount: 2, share });
 ```
 */
export async function assignedNamesOf({
  namesPromise,
  guestCount,
  share,
}: {
  readonly namesPromise: Promise<readonly string[]>;
  readonly guestCount: number;
  readonly share: GuestShare;
}): Promise<readonly string[]> {
  if (share.accountOnly)
    return [];
  /**
   Every test the archive listed, shared over the suite guests by measured time.
   */
  const allNames = await namesPromise;
  return partitionAddSuiteTests({
    names: allNames,
    guestCount,
  },)[share.index] ?? [];
}

/**
 A failed share result, carrying the tests assigned to this guest.

 @param share - this guest's position and role

 @param namesPromise - every test name the archive listed

 @param guestCount - how many suite guests the tests are shared over

 @param failureReason - what kept the share from returning a log

 @param standingMachines - machines this share's failed destroys left standing

 @returns the failure result

 @example
 ```ts
 await failureResultOf({ share, namesPromise, guestCount: 2, failureReason: 'guest gone', standingMachines: [] });
 ```
 */
export async function failureResultOf({
  share,
  namesPromise,
  guestCount,
  failureReason,
  standingMachines,
}: {
  readonly share: GuestShare;
  readonly namesPromise: Promise<readonly string[]>;
  readonly guestCount: number;
  readonly failureReason: string;
  readonly standingMachines: readonly StandingMachine[];
}): Promise<GuestShareResult> {
  return {
    log: {
      label: share.name,
      assignedNames: await assignedNamesOf({
        namesPromise,
        guestCount,
        share,
      },),
      failureReason,
    },
    timings: [],
    ...((standingMachines.length === 0) ? {} : { standingMachines, }),
  };
}

/**
 Destroy the guest after a failed attempt, naming a machine that remains standing.

 @param options - the run's options, naming the backend for the standing machine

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
  options,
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
  /**
   The backend the standing machine is on.
   */
  const { backend, } = options;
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
    standingMachines.push({
      name: share.name,
      backendKind: backend.kind,
    },);
    console.error(`zfs add suite: destroying '${share.name}' after a failed attempt also failed: ${words}`,);
    return words;
  }
}

//endregion Guest-share helpers
