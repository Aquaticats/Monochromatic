// Starting every share of an add-suite plan side by side, reusing a precreated guest's create when its name matches.
//
// What:  remembers every plan share's guest name for the suite's signal handler and starts one share per guest, each
//        handed its matching precreated guest from the measured-plan prewarm.
// Why here: the orchestrator stays one readable whole-suite flow while this repeated per-share wiring lives apart.

import {
  runOneGuestShare,
  type ArchiveOutcome,
  type GuestShare,
  type GuestShareResult,
} from './one-add-suite-guest-share.ts';
import {
  backendForShareOf,
} from './the-add-suite-guest-share-helpers.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import type {
  PrecreatedGuest,
} from './prewarming-add-suite-guests.ts';
import type {
  SuiteMachines,
} from './the-suite-ends-its-machines-when-stopped.ts';

//region Starting shares

/**
 Start every share's guest side by side, each with its own name, reusing a precreated create whose name matches.

 @param options - the run's options

 @param shares - every share of the plan

 @param archivePromise - the shared archive build, already succeeded before shares start

 @param abortSignal - the suite's archive-failure signal

 @param storedModuleDirectories - folders a guest may use for the stored OpenZFS module

 @param precreatedByName - precreated guests by the share names they will serve

 @param machines - the suite's remembered machines

 @returns each share's result, in plan order

 @example
 ```ts
 await startTheAddSuiteShares({ options, shares, archivePromise, abortSignal: archiveAbort.signal, storedModuleDirectories, precreatedByName, machines });
 ```
 */
export async function startTheAddSuiteShares({
  options,
  shares,
  archivePromise,
  abortSignal,
  storedModuleDirectories,
  precreatedByName,
  machines,
}: {
  readonly options: Options;
  readonly shares: readonly GuestShare[];
  readonly archivePromise: Promise<ArchiveOutcome>;
  readonly abortSignal: AbortSignal;
  readonly storedModuleDirectories: readonly string[];
  readonly precreatedByName: ReadonlyMap<string, PrecreatedGuest>;
  readonly machines: SuiteMachines;
},): Promise<readonly GuestShareResult[]> {
  for (const share of shares)
    machines.add({
      name: share.name,
      backendKind: backendForShareOf({
        options: {
          ...options,
          name: share.name,
        },
      },)
        .kind,
    },);
  return await Promise.all(shares.map(function startShare(share,): Promise<GuestShareResult> {
    /**
     The precreated guest whose name matches this share, when one did.
     */
    const precreated = precreatedByName.get(share.name,);
    return runOneGuestShare({
      options,
      share,
      archivePromise,
      abortSignal,
      storedModuleDirectories,
      ...((precreated === undefined) ? {} : { precreated, }),
    },);
  },),);
}

//endregion Starting shares
