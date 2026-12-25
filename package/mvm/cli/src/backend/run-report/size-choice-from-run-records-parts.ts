/**
 Parts of the record-based size choice: its thresholds, the observation medians
 and the neighbour and memory floors the pure choice reads.

 @module
 */

import type { ProviderSize } from './run-size-choice-types.ts';
import { DEFAULT_FLOOR_VCPUS } from '../size-request.ts';
import type { RunRecord } from './run-record-store.ts';

//region Constants

/**
 Smallest number of virtual CPUs a chosen size may have: the owner's floor,
 because a machine with one processor cannot show whether another would cost less.
 */
export const MINIMUM_CHOSEN_VCPUS = 2;

/**
 Share of the cheapest cost within which a dearer size counts as nearly equal,
 so the faster size is taken instead of a slower one that saves only noise.
 */
export const NEARLY_EQUAL_COST_SHARE = 0.05;

/**
 Share of the highest measured memory added on top of the peak, so a run that
 peaks near its limit still has room to finish rather than being killed.
 */
export const MEMORY_HEADROOM_SHARE = 0.25;

/**
 What the memory of a machine is multiplied by after a run on it lost a process
 to the memory killer. How much such a run needed is unknown, and every step
 that is still too small costs a whole failed run, so the step is large.
 */
export const MEMORY_AFTER_KILL_FACTOR = 2;

/**
 Bytes in one gibibyte for converting measured memory peaks.
 */
export const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 Smallest memory any chosen size asks for, in gibibytes.
 */
const MINIMUM_CHOSEN_MEMORY_GIB = 1;

/**
 Reason words recorded beside a choice.
 */
export type SizeChoiceReason =
  | 'no-history'
    | 'cheapest-record'
    | 'smaller-neighbour'
    | 'larger-neighbour';

//endregion Constants

//region Shapes

/**
 One observation of a job at one processor count, with medians of its records.
 */
export type SizeObservation = {
  readonly vcpus: number;
  readonly medianCost: number;
  readonly medianDurationSeconds: number;
  readonly medianHighestProcessors: number;
  readonly medianAverageProcessors: number;
  readonly records: readonly RunRecord[];
};

//endregion Shapes

//region Helpers

/**
 Tests whether a value is a finite number.

 @param value - value under test

 @returns whether it is a finite number
 */
function isFiniteNumber(value: unknown,): value is number {
  return ((typeof value) === 'number') && Number.isFinite(value,);
}

/**
 Answers the middle value of a non-empty list, averaging the two middles of an
 even count.

 @param values - numbers to take the median of

 @returns the median, or zero when the list is empty

 @example
 ```ts
 medianOf([1, 2, 3]); // 2
 ```
 */
export function medianOf(values: readonly number[],): number {
  if (values.length === 0)
    return 0;
  /**
   Values in ascending order.
   */
  const sorted = values.toSorted(function ascending(
    left,
    right,
  ) {
    return left - right;
  },);
  /**
   Index of the upper middle value.
   */
  const middle = Math.floor(sorted.length / 2,);
  if ((sorted.length % 2) === 1)
    return sorted[middle] ?? 0;
  /**
   Lower middle value.
   */
  const lower = sorted[middle - 1] ?? 0;
  /**
   Upper middle value.
   */
  const upper = sorted[middle] ?? 0;
  return (lower + upper) / 2;
}

/**
 Whether a record is a run that lost a process to the memory killer, however it
 ended. Such a run mostly ends as a failure, and its cost says nothing, but the
 next run must not take the same memory again.

 The parameter is unknown because a record file can hold any JSON.

 @param record - record under test

 @returns whether the record says that its machine had too little memory

 @example
 ```ts
 isRunThatRanOutOfMemory({ usage: { memoryKills: 1, peakMemoryBytes: 4 } }); // true
 ```
 */
export function isRunThatRanOutOfMemory(record: unknown,): record is RunRecord {
  if (((typeof record) !== 'object') || (record === null))
    return false;
  /**
   Usage seen as possibly malformed, checked before use.
   */
  const { usage, } = record as { readonly usage?: unknown; };
  if (((typeof usage) !== 'object') || (usage === null))
    return false;
  /**
   The two numbers of the usage that are read.
   */
  const {
    memoryKills,
    peakMemoryBytes,
  } = usage as {
    readonly memoryKills?: unknown;
    readonly peakMemoryBytes?: unknown;
  };
  return isFiniteNumber(memoryKills,)
    && (memoryKills >= 1)
    && isFiniteNumber(peakMemoryBytes,);
}

/**
 Whether a record is a successful measured run that states what it cost.

 The parameter is unknown because a record file can hold any JSON, and a
 malformed or foreign record must be skipped rather than throw.

 @param record - record under test

 @returns whether the record contributes to a size choice

 @example
 ```ts
 isUsableRunRecord(record); // true for a successful measured record
 ```
 */
export function isUsableRunRecord(record: unknown,): record is RunRecord {
  if (((typeof record) !== 'object') || (record === null))
    return false;
  /**
   Record seen as possibly malformed fields, checked before use.
   */
  const candidate = record as {
    readonly commandSeconds?: unknown;
    readonly cost?: unknown;
    readonly setupSeconds?: unknown;
    readonly size?: unknown;
    readonly status?: unknown;
    readonly usage?: unknown;
  };
  if ((candidate.status !== 0)
    || ((typeof candidate.cost) !== 'object')
    || (candidate.cost === null)
    || ((typeof candidate.size) !== 'object')
    || (candidate.size === null)
    || ((typeof candidate.usage) !== 'object')
    || (candidate.usage === null))
    return false;
  /**
   Price fields seen as possibly malformed, checked before use.
   */
  const price = candidate.cost as {
    readonly amount?: unknown;
    readonly currency?: unknown;
  };
  /**
   Size fields seen as possibly malformed, checked before use.
   */
  const watchedSize = candidate.size as {
    readonly memoryGiB?: unknown;
    readonly vcpus?: unknown;
  };
  /**
   Usage fields seen as possibly malformed, checked before use.
   */
  const used = candidate.usage as {
    readonly averageProcessors?: unknown;
    readonly highestProcessors?: unknown;
    readonly memoryKills?: unknown;
    readonly peakMemoryBytes?: unknown;
  };
  return isFiniteNumber(price.amount,)
    && (price.amount >= 0)
    && ((typeof price.currency) === 'string')
    && (price.currency !== '')
    && isFiniteNumber(used.averageProcessors,)
    && isFiniteNumber(used.highestProcessors,)
    && isFiniteNumber(used.peakMemoryBytes,)
    && ((used.memoryKills === undefined)
      || isFiniteNumber(used.memoryKills,))
    && isFiniteNumber(candidate.setupSeconds,)
    && isFiniteNumber(candidate.commandSeconds,)
    && isFiniteNumber(watchedSize.vcpus,)
    && Number.isInteger(watchedSize.vcpus,)
    && (watchedSize.vcpus >= 1)
    && ((watchedSize.memoryGiB === undefined)
      || (isFiniteNumber(watchedSize.memoryGiB,)
        && (watchedSize.memoryGiB > 0)));
}

/**
 Groups the usable records of one currency by processor count and takes each
 size's medians.

 @param records - records already filtered to usable ones of one currency

 @returns one observation per processor count, in ascending processor order

 @example
 ```ts
 observationsOf(records); // one observation per processor count
 ```
 */
export function observationsOf(records: readonly RunRecord[],): readonly SizeObservation[] {
  /**
   Records grouped by their recorded processor count.
   */
  const grouped = new Map<number, RunRecord[]>();
  for (const record of records) {
    /**
     Processor count this record ran at.
     */
    const vcpus = record.size
      ?.vcpus;
    if (vcpus === undefined)
      continue;
    /**
     Records already grouped under this count.
     */
    const list = grouped.get(vcpus,);
    if (list === undefined)
      grouped.set(
        vcpus,
        [record,],
      );
    else
      list.push(record,);
  }
  /**
   Processor counts observed, ascending.
   */
  const keys = [...grouped.keys()].toSorted(function ascending(
    left: number,
    right: number,
  ): number {
    return left - right;
  },);
  return keys.map(function observe(vcpus: number,): SizeObservation {
    /**
     Records observed at this processor count.
     */
    const list = grouped.get(vcpus,) ?? [];
    return {
      medianAverageProcessors: medianOf(list.map(function averageOf(record,) {
        return record.usage
          .averageProcessors;
      },),),
      medianCost: medianOf(list.map(function costOf(record,) {
        return record.cost
          ?.amount
          ?? 0;
      },),),
      medianDurationSeconds: medianOf(list.map(function timeOf(record,) {
        return record.setupSeconds + record.commandSeconds;
      },),),
      medianHighestProcessors: medianOf(list.map(function highestOf(record,) {
        return record.usage
          .highestProcessors;
      },),),
      records: list,
      vcpus,
    };
  },);
}

/**
 Picks the cheapest observation, taking the faster one when costs are nearly
 equal.

 @param observations - every observed size

 @returns the observation to repeat or move away from

 @example
 ```ts
 cheapestObservation(observations);
 ```
 */
export function cheapestObservation(observations: readonly SizeObservation[],): SizeObservation {
  /**
   Cheapest cost among all observed sizes.
   */
  const lowestCost = Math.min(...observations.map(function costOf(item,) {
    return item.medianCost;
  },),);
  /**
   Ceiling of the costs that count as nearly equal to the cheapest.
   */
  const nearCost = lowestCost * (1 + NEARLY_EQUAL_COST_SHARE);
  /**
   Sizes whose costs are nearly equal to the cheapest.
   */
  const near = observations.filter(function nearLowest(item,) {
    return item.medianCost <= nearCost;
  },);
  /**
   Cheapest observation among the near-priced ones, faster first.
   */
  const [fastest,] = near.toSorted(function fasterFirst(
    left,
    right,
  ) {
    if (left.medianDurationSeconds !== right.medianDurationSeconds)
      return left.medianDurationSeconds - right.medianDurationSeconds;
    if (left.medianCost !== right.medianCost)
      return left.medianCost - right.medianCost;
    return left.vcpus - right.vcpus;
  },);
  return fastest
    ?? observations[0]
    ?? {
      medianAverageProcessors: 0,
      medianCost: 0,
      medianDurationSeconds: 0,
      medianHighestProcessors: 0,
      records: [],
      vcpus: DEFAULT_FLOOR_VCPUS,
    };
}

/**
 Lists the distinct processor counts a provider offers, ascending and at or
 above the chosen minimum.

 @param providerSizes - provider catalogue, empty when the provider has no fixed list

 @returns offered processor counts

 @example
 ```ts
 offeredVcpusOf([{ vcpus: 2 }, { vcpus: 4 }]); // [2, 4]
 ```
 */
export function offeredVcpusOf(providerSizes: readonly ProviderSize[],): readonly number[] {
  /**
   Distinct offered processor counts, filtered and sorted.
   */
  const offered = new Set<number>();
  for (const size of providerSizes) {
    if (Number.isInteger(size.vcpus,) && (size.vcpus >= MINIMUM_CHOSEN_VCPUS))
      offered.add(size.vcpus,);
  }
  return [...offered].toSorted(function ascending(
    left,
    right,
  ) {
    return left - right;
  },);
}

/**
 Maps a wanted processor count to the provider's offered counts: the largest
 offered count no bigger than wanted, else the smallest offered count, or wanted
 itself when no list was supplied.

 @param offered - offered processor counts, ascending

 @param wanted - processor count the rule asks for

 @returns processor count to request

 @example
 ```ts
 offeredTarget({ offered: [2, 4, 8], wanted: 3 }); // 2
 ```
 */
export function offeredTarget({
  offered,
  wanted,
}: {
  readonly offered: readonly number[];
  readonly wanted: number;
},): number {
  if (offered.length === 0)
    return wanted;
  /**
   Offered counts at or below the wanted one.
   */
  const below = offered.filter(function atMost(count,) {
    return count <= wanted;
  },);
  if (below.length > 0)
    return below.at(-1,) ?? wanted;
  return offered[0] ?? wanted;
}

/**
 Whether a neighbour was already tried and did no better than the cheapest size,
 so it must not be tried again while those records stand.

 @param neighbour - observation at the neighbour processor count, when tried

 @param chosen - cheapest observation

 @returns whether to stay at the chosen size

 @example
 ```ts
 neighbourWasNoBetter({ chosen, neighbour });
 ```
 */
export function neighbourWasNoBetter({
  chosen,
  neighbour,
}: {
  readonly chosen: SizeObservation;
  readonly neighbour?: SizeObservation;
},): boolean {
  if (neighbour === undefined)
    return false;
  if (neighbour.medianCost > chosen.medianCost)
    return true;
  return (neighbour.medianCost <= (chosen.medianCost * (1 + NEARLY_EQUAL_COST_SHARE)))
    && (neighbour.medianDurationSeconds >= chosen.medianDurationSeconds);
}

/**
 Computes the memory floor a chosen size must ask for: the memory the cheapest
 recorded size already had, the highest measured peak plus headroom, and a large
 step above any machine on which a run lost a process to the memory killer.

 @param chosen - records of the chosen size, empty when none matched

 @param records - usable records the choice rests on, and every run that ran out of memory

 @returns memory floor in whole gibibytes

 @example
 ```ts
 memoryFloorOf({ chosen, records });
 ```
 */
export function memoryFloorOf({
  chosen,
  records,
}: {
  readonly chosen: readonly RunRecord[];
  readonly records: readonly RunRecord[];
},): number {
  /**
   Memory the chosen size's machines were made with, median when several differed.
   */
  const recordedMemory = medianOf(chosen.flatMap(function memoryOf(record,) {
    /**
     Memory this record states, when any.
     */
    const recorded = record.size
      ?.memoryGiB;
    return (recorded === undefined) ? [] : [recorded];
  },),);
  /**
   Highest measured memory peak in bytes across the records.
   */
  const peakBytes = records.reduce(
    function highestPeak(
      best,
      record,
    ) {
      return Math.max(
        best,
        record.usage
          .peakMemoryBytes,
      );
    },
    0,
  );
  /**
   Peak memory plus headroom, rounded up to whole gibibytes.
   */
  const peakFloor = Math.ceil(
    (peakBytes / BYTES_PER_GIBIBYTE) * (1 + MEMORY_HEADROOM_SHARE),
  );
  /**
   Memory asked for after the largest machine on which a run lost a process to the memory killer.
   */
  const killFloor = records.reduce(
    function highestKillFloor(
      best,
      record,
    ) {
      /**
       Memory kills this run recorded.
       */
      const killCount = record.usage
        .memoryKills;
      if (killCount < 1) {
        return best;
      }
      /**
       Memory that killed run's machine had, or its peak when not recorded.
       */
      const had = record.size
        ?.memoryGiB
        ?? Math.ceil(
          record.usage
            .peakMemoryBytes
            / BYTES_PER_GIBIBYTE,
        );
      return Math.max(
        best,
        had * MEMORY_AFTER_KILL_FACTOR,
      );
    },
    0,
  );
  return Math.ceil(Math.max(
    recordedMemory,
    peakFloor,
    killFloor,
    MINIMUM_CHOSEN_MEMORY_GIB,
  ),);
}


//endregion Helpers
