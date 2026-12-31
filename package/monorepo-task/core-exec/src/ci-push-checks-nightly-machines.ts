/**
 The bound on how many of GitHub's machines a whole nightly run holds, and the numbered concurrency slots that enforce it.

 A whole run nobody waits for (the schedule and a manual dispatch over the whole tree) puts every job it starts into one of
 a fixed set of numbered concurrency slots. Each slot is a concurrency group of the run with `queue: max`, so one job runs
 at a time in each slot and the rest wait in FIFO order. A branch check for chosen checks or packages takes no slot: every
 one of its jobs has a group of its own. The check chooser writes the slot number into each running matrix leg that
 holds a GitHub machine, and the workflow gives each single-machine job its own numbered slot.

 @module
 */

import type {
  RunKind,
} from './ci-push-checks-decision.ts';

//region The bound and the slots

/**
 The most GitHub machines a whole nightly run may hold at once: 12 of the account's 20, leaving 8 free for push runs,
 branch checks, product releases and the other workflows of the account's repositories.

 The desktop player's Windows job, called from `.github/workflows/music-player-tests-on-windows-and-mac.yml`, stays on
 GitHub at night and is outside these slot groups, so a run that starts it uses one fewer slot below.
 */
export const NIGHTLY_GITHUB_MACHINES: number = 12;

/**
 The check whose called workflow runs the desktop player's Windows tests on a GitHub machine outside the slot groups.
 */
export const NIGHTLY_DESKTOP_TESTS_CHECK_ID = 'music-player-desktop-tests';

/**
 How many GitHub machines a run that starts the desktop player's Windows tests holds outside the slot groups.
 */
export const NIGHTLY_MACHINES_OUTSIDE_SLOTS: number = 1;

/**
 How many numbered slots the jobs of a run share while the desktop player's Windows tests hold the one machine outside them.
 */
export const NIGHTLY_SLOTS: number = NIGHTLY_GITHUB_MACHINES - NIGHTLY_MACHINES_OUTSIDE_SLOTS;

/**
 The number both the fixed slots of single jobs and the counted slots of matrix legs start at.
 */
export const NIGHTLY_FIRST_SLOT: number = 0;

/**
 One check's plan answer as the slot count reads it: which check it is and whether it runs.
 */
export type NightlyCheckAnswer = {
  /**
   The check's id.
   */
  readonly id: string;
  /**
   Whether the check runs.
   */
  readonly run: boolean;
};

/**
 How many numbered slots this run's jobs may use: one fewer when the desktop player's Windows tests run, because that
 called workflow's Windows job holds a GitHub machine of its own beside the slots.

 @param decisions - the run's plan answers

 @returns the number of numbered slots the run's jobs share

 @example
 ```ts
 nightlySlotCountOf({ decisions: [] }); // 12
 ```
 */
export function nightlySlotCountOf({
  decisions,
}: {
  readonly decisions: readonly NightlyCheckAnswer[];
},): number {
  /**
   Whether the desktop player's Windows tests run in this run.
   */
  const desktopRuns = decisions.some(function isDesktop(candidate: NightlyCheckAnswer,): boolean {
    return (candidate.id === NIGHTLY_DESKTOP_TESTS_CHECK_ID) && candidate.run;
  },);
  return desktopRuns ? NIGHTLY_SLOTS : NIGHTLY_GITHUB_MACHINES;
}

/**
 Whether a run is bounded to the numbered slots: the schedule, and a manual run that names no checks, packages or cases
 and so covers the whole tree. A manual run for chosen checks or packages is a branch check and takes no numbered slot.

 @param kind - the kind of run

 @param namedChecks - the checks a manual run names, empty when it names none

 @param namedPackages - the packages a manual run names, empty when it names none

 @param namedCases - the guard cases a manual run names, empty when it names none

 @returns whether the run's jobs share the numbered slots

 @example
 ```ts
 boundedRunOf({ kind: 'schedule', namedChecks: [], namedPackages: [], namedCases: [] }); // true
 ```
 */
export function boundedRunOf({
  kind,
  namedChecks,
  namedPackages,
  namedCases,
}: {
  readonly kind: RunKind;
  readonly namedChecks: readonly string[];
  readonly namedPackages: readonly string[];
  readonly namedCases: readonly string[];
},): boolean {
  if (kind === 'schedule') return true;
  if (kind !== 'dispatch') return false;
  if (namedChecks.length > 0) return false;
  if (namedPackages.length > 0) return false;
  return namedCases.length === 0;
}

//endregion The bound and the slots

//region Slots in a matrix

/**
 The legs of one matrix while each GitHub leg is given its slot.
 */
type SlottedMatrixState = {
  /**
   The legs given so far.
   */
  readonly legs: readonly Readonly<Record<string, unknown>>[];
  /**
   The next slot number after them.
   */
  readonly nextSlot: number;
};

/**
 Whether a parsed JSON value is an object whose keys can be copied.

 @param value - the parsed value

 @returns whether the value is a non-null, non-array object

 @example
 ```ts
 isObjectRecord({ shard: 1 }); // true
 ```
 */
function isObjectRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object') return false;
  if (value === null) return false;
  return !Array.isArray(value,);
}

/**
 One matrix with a slot number on each leg, and the next slot number after it.

 @param matrix - the matrix JSON text the check chooser built

 @param firstSlot - the first slot number this matrix takes

 @param slotCount - how many numbered slots the run's jobs share

 @returns the matrix JSON with each leg's `slot`, and the next free slot number

 @throws {@link Error} When the matrix text is not a JSON array of objects

 @example
 ```ts
 slottedMatrixOf({ matrix: '[{"shard":1,"shards":1}]', firstSlot: 0, slotCount: 12 });
 // { matrix: '[{"shard":1,"shards":1,"slot":0}]', nextSlot: 1 }
 ```
 */
export function slottedMatrixOf({
  matrix,
  firstSlot,
  slotCount,
}: {
  readonly matrix: string;
  readonly firstSlot: number;
  readonly slotCount: number;
},): {
  readonly matrix: string;
  readonly nextSlot: number;
} {
  /**
   The parsed matrix legs.
   */
  const parsed: unknown = JSON.parse(matrix,);
  if (!Array.isArray(parsed,)) throw new Error(`a matrix must be a JSON array: ${matrix}`,);
  /**
   Each leg with its slot number, and the next slot after the last leg that took one.
   */
  const slotted = parsed.reduce(
    function withSlot(
      state: SlottedMatrixState,
      leg: unknown,
    ): SlottedMatrixState {
      if (!isObjectRecord(leg,)) {
        throw new Error(`a matrix leg must be a JSON object: ${matrix}`,);
      }
      /**
       A leg on a Namespace machine holds none of GitHub's machines, so it takes no slot.
       */
      const namespace = leg.namespace === true;
      /**
       The leg with this leg's slot, when it takes one.
       */
      const result: Readonly<Record<string, unknown>> = namespace
        ? { ...leg, }
        : {
          ...leg,
          slot: state.nextSlot % slotCount,
        };
      return {
        legs: [
          ...state.legs,
          result,
        ],
        nextSlot: namespace ? state.nextSlot : state.nextSlot + 1,
      };
    },
    {
      legs: [],
      nextSlot: firstSlot,
    },
  );
  return {
    matrix: JSON.stringify(slotted.legs,),
    nextSlot: slotted.nextSlot,
  };
}

//endregion Slots in a matrix
