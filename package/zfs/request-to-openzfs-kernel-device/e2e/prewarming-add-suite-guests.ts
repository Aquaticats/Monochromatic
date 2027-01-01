// Making the guests of the measured plan while the add-suite archive builds, and removing the ones the archive's list
// turns out not to need.
//
// What:  builds the measured plan before the archive's list exists, starts one guest create for every share of it while
//        the archive machine stands and its build is still under way, hands a plan share its already-started create,
//        and destroys every prewarmed machine the real plan does not use, including when the archive fails.
// Why measured plan:  the archive's list is only known when the machine's build ends, and a guest needs the archive
//        and its OpenZFS module only after it has been made, so guest creates can overlap the archive build.

import {
  mkdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  endOfASuiteGuest,
} from './the-add-suite-guest-share-helpers.ts';
import {
  addSuitePlanBeforeTheArchiveListOf,
} from './the-add-suite-share-plan.ts';
import {
  guestNameOfShare,
  rentedSharesOfPlan,
} from './the-add-suite-rented-shares.ts';
import {
  createTheGuestAsAProgram,
  destroyTheGuestAsAProgram,
} from './running-the-recipe-create-and-destroy-steps.ts';
import type {
  StandingMachine,
} from './the-add-suite-standing-machines.ts';
import {
  PREPARE_FOR_PREBUILT_TESTS,
} from './the-guest-and-openzfs-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import type {
  SuiteMachines,
} from './the-suite-ends-its-machines-when-stopped.ts';

//region Constants

/**
 Milliseconds to wait after the archive machine is listed before starting the measured plan's guest creates, so an
 archive build that already finished (a cached build or the stand-in) starts no guest at all.
 */
export const PREWARM_GRACE_MS = 100;

//endregion Constants

//region Types

/**
 One guest whose create is under way while the archive builds.

 The outcome never rejects: a failed create already removed the machine it asked for, and the caller decides whether a
 plan share retries or an unused guest is simply dropped.
 */
export type PrecreatedGuest = {
  readonly name: string;
  /**
   The options the prewarmed create and later removal run with, shaped as one plan share's attempt options.
   */
  readonly guestOptions: Options;
  /**
   Whether this create's child program confirmed success and the machine may stand.
   */
  readonly state: { mayExist: boolean };
  /**
   When the create child started.
   */
  readonly startedAt: number;
  /**
   What the create answered: success, or the failure text.
   */
  readonly outcome: Promise<{ readonly ok: true } | {
    readonly ok: false;
    readonly errorText: string;
  }>;
};

//endregion Types

//region Predicted shares

/**
 The guest names the measured plan asks for before the archive's list exists.

 Only the whole-suite run (no `--suite-only` word) is predicted; a narrowed run starts its guests after its list.

 @param options - the run's options

 @param suiteOnly - the narrowing word, empty for the whole suite

 @returns the guest names in plan order, empty for a narrowed run

 @example
 ```ts
 prewarmGuestNamesOf({ options, suiteOnly: '' });
 ```
 */
export function prewarmGuestNamesOf({
  options,
  suiteOnly,
}: {
  readonly options: Pick<Options, 'name'>;
  readonly suiteOnly: string;
},): readonly string[] {
  if (suiteOnly !== '')
    return [];
  /**
   The shares the measured list gives.
   */
  const shares = rentedSharesOfPlan({
    options,
    plan: { shares: addSuitePlanBeforeTheArchiveListOf(), },
  },);
  return shares.map(function nameOf(share: { readonly name: string },): string {
    return share.name;
  },);
}

/**
 The name of a prewarmed guest from the measured plan, for a plan whose real shares may differ.

 @param runName - the run's name

 @param index - plan index

 @param module - plan module label

 @returns the guest name

 @example
 ```ts
 predictedGuestNameOf({ runName: 'suite', index: 0, module: 'add-family' });
 ```
 */
export function predictedGuestNameOf({
  runName,
  index,
  module,
}: {
  readonly runName: string;
  readonly index: number;
  readonly module: string;
},): string {
  return guestNameOfShare({
    runName,
    share: { index, module, },
  },);
}

//endregion Predicted shares

//region Precreating

/**
 The options one prewarmed guest's create and later steps run with.

 @param options - the suite's run options

 @param name - this guest's name

 @returns the guest options for this name's attempt folder

 @example
 ```ts
 prewarmedGuestOptionsOf({ options, name: 'suite-part-1' });
 ```
 */
function prewarmedGuestOptionsOf({
  options,
  name,
}: {
  readonly options: Options;
  readonly name: string;
},): Options {
  /**
   The options whose name is this guest's.
   */
  const named: Options = {
    ...options,
    name,
  };
  return {
    ...options,
    ...endOfASuiteGuest({ options: named, },),
    step: PREPARE_FOR_PREBUILT_TESTS,
    name,
    logDir: join(
      options.logDir,
      'guests',
      name,
      'attempt-1',
    ),
    addTestsBuildDir: options.addTestsBuildDir ?? join(
      options.logDir,
      'add-tests-build',
    ),
  };
}

/**
 Start one guest create for a prewarmed name, remembering the name for the suite's signal handler.

 @param options - the suite's run options

 @param name - this guest's name

 @param machines - the suite's remembered machines

 @returns the precreated guest state

 @example
 ```ts
 const guest = await startPrewarmedGuest({ options, name: 'suite-part-1', machines });
 ```
 */
export async function startPrewarmedGuest({
  options,
  name,
  machines,
}: {
  readonly options: Options;
  readonly name: string;
  readonly machines: SuiteMachines;
},): Promise<PrecreatedGuest> {
  /**
   The guest options this name runs with.
   */
  const guestOptions = prewarmedGuestOptionsOf({
    options,
    name,
  },);
  await mkdir(
    guestOptions.logDir,
    { recursive: true, },
  );
  machines.add({
    name,
    backendKind: guestOptions.backend.kind,
  },);
  /**
   Whether the create child confirmed a machine may exist.
   */
  const state = { mayExist: false, };
  /**
   When the create child started.
   */
  const startedAt = Date.now();
  /**
   What the create answered, held here so an unused guest can be dropped without an unhandled rejection.
   */
  const outcome = createTheGuestAsAProgram({ options: guestOptions, endsWithArchive: false, },)
    .then(function made(): { readonly ok: true } {
      state.mayExist = true;
      return { ok: true, };
    },)
    .catch(function failed(error: unknown): {
      readonly ok: false;
      readonly errorText: string;
    } {
      return {
        ok: false,
        errorText: String(error,),
      };
    },);
  return {
    name,
    guestOptions,
    state,
    startedAt,
    outcome,
  };
}

/**
 Start one create for every predicted guest name side by side.

 @param options - the suite's run options

 @param suiteOnly - the narrowing word, empty for the whole suite

 @param machines - the suite's remembered machines

 @returns one precreated guest per predicted name

 @example
 ```ts
 const precreated = await startPrewarmedGuests({ options, suiteOnly: '', machines });
 ```
 */
export async function startPrewarmedGuests({
  options,
  suiteOnly,
  machines,
}: {
  readonly options: Options;
  readonly suiteOnly: string;
  readonly machines: SuiteMachines;
},): Promise<readonly PrecreatedGuest[]> {
  /**
   The predicted guest names.
   */
  const names = prewarmGuestNamesOf({ options, suiteOnly, },);
  if (names.length === 0)
    return [];
  console.log(`zfs add suite: starting the creates of the ${String(names.length,)} measured-plan guests while the archive builds`,);
  return await Promise.all(names.map(async function startOne(name: string,): Promise<PrecreatedGuest> {
    return await startPrewarmedGuest({
      options,
      name,
      machines,
    },);
  },),);
}

/**
 Start the measured plan's guest creates when the archive machine stands and its build is still running.

 @param options - the suite's run options

 @param suiteOnly - the narrowing word, empty for the whole suite

 @param machines - the suite's remembered machines

 @param archivePromise - the archive build promise, which ends the grace at once when it settles

 @param abortSignal - the suite's archive-failure signal

 @returns the precreated guests, empty when the archive ended before their start or no guest is predicted

 @example
 ```ts
 const precreated = await prewarmWhileArchiveBuilds({ options, suiteOnly, machines, archivePromise, abortSignal });
 ```
 */
export async function prewarmWhileArchiveBuilds({
  options,
  suiteOnly,
  machines,
  archivePromise,
  abortSignal,
}: {
  readonly options: Options;
  readonly suiteOnly: string;
  readonly machines: SuiteMachines;
  readonly archivePromise: Promise<unknown>;
  readonly abortSignal: AbortSignal;
},): Promise<readonly PrecreatedGuest[]> {
  /**
   Whether the archive had already settled during the grace.
   */
  const marker = { ended: false, };
  void archivePromise.then(function ended(): void {
    marker.ended = true;
  },);
  await Promise.race([
    delay(PREWARM_GRACE_MS,),
    archivePromise,
  ],);
  if (marker.ended || abortSignal.aborted)
    return [];
  return await startPrewarmedGuests({
    options,
    suiteOnly,
    machines,
  },);
}

/**
 Split the precreated guests between the real plan's share names and the guests to destroy.

 @param precreated - the precreated guests

 @param shareNames - every guest name the real plan uses

 @param archiveOk - whether the archive succeeded

 @returns the precreated guest by share name, and the guests to end

 @example
 ```ts
 const { byName, unused } = matchPrewarmedGuests({ precreated, shareNames, archiveOk: true });
 ```
 */
export function matchPrewarmedGuests({
  precreated,
  shareNames,
  archiveOk,
}: {
  readonly precreated: readonly PrecreatedGuest[];
  readonly shareNames: readonly string[];
  readonly archiveOk: boolean;
},): {
  readonly byName: ReadonlyMap<string, PrecreatedGuest>;
  readonly unused: readonly PrecreatedGuest[];
} {
  /**
   The precreated guest for each plan share name.
   */
  const byName = new Map(precreated.map(function pairOf(guest: PrecreatedGuest,): readonly [string, PrecreatedGuest] {
    return [
      guest.name,
      guest,
    ];
  },),);
  /**
   The guests this plan does not use, or every precreated guest when the archive failed.
   */
  const unused = archiveOk
    ? precreated.filter(function notInPlan(guest: PrecreatedGuest,): boolean {
      return !shareNames.includes(guest.name,);
    },)
    : precreated;
  return { byName, unused, };
}

//endregion Precreating

//region Removing unused prewarmed guests

/**
 Destroy one prewarmed guest the real plan does not use, or after the archive failed.

 @param precreated - the guest to end

 @param machines - the suite's remembered machines

 @returns the standing machine when the destroy did not confirm it gone

 @example
 ```ts
 await destroyPrecreatedGuest({ precreated, machines });
 ```
 */
export async function destroyPrecreatedGuest({
  precreated,
  machines,
}: {
  readonly precreated: PrecreatedGuest;
  readonly machines: SuiteMachines;
},): Promise<StandingMachine | undefined> {
  /**
   What the prewarmed create answered.
   */
  const created = await precreated.outcome;
  if (!created.ok) {
    machines.remove(precreated.name,);
    return undefined;
  }
  if (!precreated.state.mayExist) {
    machines.remove(precreated.name,);
    return undefined;
  }
  try {
    await destroyTheGuestAsAProgram({ options: precreated.guestOptions, endsWithArchive: false, },);
    machines.remove(precreated.name,);
    return undefined;
  }
  catch (error: unknown) {
    const { kind: backendKind, } = precreated.guestOptions.backend;
    console.error(`zfs add suite: destroying prewarmed guest '${precreated.name}' failed: ${String(error,)}`,);
    return {
      name: precreated.name,
      backendKind,
    };
  }
}

/**
 Destroy every prewarmed guest in the list, side by side, and answer the machines that still stand.

 @param precreated - guests to end

 @param machines - the suite's remembered machines

 @returns machines whose destroy did not confirm them gone

 @example
 ```ts
 await destroyPrecreatedGuests({ precreated, machines });
 ```
 */
export async function destroyPrecreatedGuests({
  precreated,
  machines,
}: {
  readonly precreated: readonly PrecreatedGuest[];
  readonly machines: SuiteMachines;
},): Promise<readonly StandingMachine[]> {
  if (precreated.length === 0)
    return [];
  /**
   What ending each prewarmed guest answered.
   */
  const ended = await Promise.all(precreated.map(async function endOne(guest: PrecreatedGuest,): Promise<StandingMachine | undefined> {
    return await destroyPrecreatedGuest({
      precreated: guest,
      machines,
    },);
  },),);
  return ended.filter(function stands(machine: StandingMachine | undefined,): machine is StandingMachine {
    return machine !== undefined;
  },);
}

//endregion Removing unused prewarmed guests
