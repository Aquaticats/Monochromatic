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
 One-based position a share name carries after `-part-`, or one when it carries none.

 @param name - the share's name

 @returns the position
 */
function partNumberInName({ name, }: { readonly name: string },): number {
  /**
   Where the part marker stands, or -1 when the name has none.
   */
  const at = name.lastIndexOf('-part-',);
  if (at === (-1))
    return 1;
  /**
   The number the marker's suffix names.
   */
  const part = Number(name.slice(at + '-part-'.length,),);
  return (Number.isInteger(part,) && (part > 0)) ? part : 1;
}

/**
 Every backend a share may be tried on, in the order this share tries them.

 `mvm`'s own `auto` picks the cheapest cloud with room for a share that can run anywhere. The delegated account
 share cannot run at Beam: Beam's kernel does not let an ordinary account read `/sys/kernel/btf/zfs`, so under
 `auto` it gets Google Cloud, and under a list it gets the listed backends without Beam. A list is rotated by the
 share's position so the shares of one suite stand in different clouds.

 @param options - the run's options, whose `name` is this share's name

 @returns the backends this share tries, the first being the one it starts on

 @throws Error when the delegated account share is offered no backend other than Beam
 */
function orderedBackendsForShareOf({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'backends' | 'name'>;
},): readonly GuestBackend[] {
  /**
   Every backend the run named, or the one it resolved when a caller built options without a list.
   */
  const named = (options.backends === undefined || options.backends.length === 0) ? [options.backend,] : options.backends;
  /**
   Whether this share runs the delegated account arm, which Beam cannot run.
   */
  const accountShare = options.name.endsWith('-account',);
  if (accountShare && named.every(function isAuto(backend: GuestBackend,): boolean {
    return backend.kind === 'auto';
  },))
    return [GUEST_BACKENDS.gcloud,];
  /**
   Backends this share may be made on.
   */
  const usable = named.filter(function canRunThisShare(backend: GuestBackend,): boolean {
    return (!accountShare) || ((backend.kind !== 'beam') && (backend.kind !== 'auto'));
  },);
  if (usable.length === 0) {
    throw new Error(
      "the delegated account share cannot run at Beam: Beam's kernel does not let an ordinary account read /sys/kernel/btf/zfs, so name another backend beside beam",
    );
  }
  /**
   First position in the rotation.
   */
  const start = (partNumberInName({ name: options.name, },) - 1) % usable.length;
  return [...usable.slice(start,), ...usable.slice(0, start,),];
}

/**
 The backend one share of a suite is made on.

 @param options - the run's options, whose `name` is this share's name

 @returns the first backend this share tries
 */
export function backendForShareOf({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'backends' | 'name'>;
},): GuestBackend {
  /**
   The first backend this share tries.
   */
  const chosen = orderedBackendsForShareOf({ options, },)[0];
  if (chosen === undefined)
    throw new Error(`no backend among the run's named backends can take share '${options.name}'`,);
  return chosen;
}

/**
 The options one suite guest is given: the backends it may be tried on and the provider's own end when it has one.

 @param options - the run's options, whose `name` is this share's name

 @returns this share's backend, its ordered backends and the provider's own end

 @example
 ```ts
 endOfASuiteGuest({ options }); // { backend: GUEST_BACKENDS.gcloud, backends: [GUEST_BACKENDS.gcloud], deleteAfter: '9000s' }
 ```
 */
export function endOfASuiteGuest({
  options,
}: {
  readonly options: Pick<Options, 'backend' | 'backends' | 'deleteAfter' | 'name'>;
},): Pick<Options, 'backend' | 'backends' | 'deleteAfter'> {
  /**
   Every backend this share tries, in order.
   */
  const backends = orderedBackendsForShareOf({ options, },);
  /**
   The backend this share starts on.
   */
  const backend = backends[0];
  if (backend === undefined)
    throw new Error(`no backend among the run's named backends can take share '${options.name}'`,);
  /**
   The caller's own time.
   */
  const { deleteAfter, } = options;
  if (deleteAfter !== undefined)
    return {
      backend,
      backends,
      deleteAfter,
    };
  return backends.every(function isGcloud(each: GuestBackend,): boolean {
    return each.kind === 'gcloud';
  },)
    ? {
      backend,
      backends,
      deleteAfter: LONGEST_WORK_OF_A_SUITE_GUEST,
    }
    : {
      backend,
      backends,
    };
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
