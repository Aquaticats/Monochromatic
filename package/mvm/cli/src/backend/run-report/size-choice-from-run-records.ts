/**
 Choosing the size a rented machine is asked for from a job's own run records.

 The choice is one pure function every rented backend reads through the shared
 ephemeral-run and run-commit helpers, so no provider keeps a rule of its own.
 A caller's own number always wins; only a run that named neither processor
 count nor memory asks this module for a size.

 @module
 */

import type { ProviderSize, RunSizeChoice } from './run-size-choice-types.ts';
import { DEFAULT_FLOOR_MEMORY_GIB, DEFAULT_FLOOR_VCPUS } from '../size-request.ts';
import {
  LARGER_SIZE_AVERAGE_SHARE,
  SMALLER_SIZE_HIGHEST_SHARE,
} from './run-summary-lines.ts';
import type { RunRecord } from './run-record-store.ts';

export type { ProviderSize, RunSizeChoice } from './run-size-choice-types.ts';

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
 Gibibytes added above the memory of the last run that lost a process to the
 memory killer, so the next run asks for strictly more than that one had.
 */
export const MEMORY_AFTER_KILL_GROWTH_GIB = 1;

/**
 Bytes in one gibibyte for converting measured memory peaks.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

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
type SizeObservation = {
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
 */
function isFiniteNumber(value: unknown,): value is number {
  return ((typeof value) === 'number') && Number.isFinite(value,);
}

/**
 Answers the middle value of a non-empty list, averaging the two middles of an
 even count.

 @param values - numbers to take the median of

 @returns the median, or zero when the list is empty
 */
export function medianOf(values: readonly number[],): number {
  if (values.length === 0)
    return 0;
  /**
   Values in ascending order.
   */
  const sorted = values.toSorted(function ascending(left, right,) {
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
 Whether a record is a successful measured run that states what it cost.

 The parameter is unknown because a record file can hold any JSON, and a
 malformed or foreign record must be skipped rather than throw.

 @param record - record under test

 @returns whether the record contributes to a size choice
 */
export function isUsableRunRecord(record: unknown,): record is RunRecord {
  if (((typeof record) !== 'object') || (record === null))
    return false;
  const candidate = record as {
    readonly commandSeconds?: unknown;
    readonly cost?: { readonly amount?: unknown; readonly currency?: unknown; };
    readonly setupSeconds?: unknown;
    readonly size?: { readonly memoryGiB?: unknown; readonly vcpus?: unknown; };
    readonly status?: unknown;
    readonly usage?: {
      readonly averageProcessors?: unknown;
      readonly highestProcessors?: unknown;
      readonly memoryKills?: unknown;
      readonly peakMemoryBytes?: unknown;
    };
  };
  return (candidate.status === 0)
    && (candidate.cost !== undefined)
    && isFiniteNumber(candidate.cost.amount,)
    && (candidate.cost.amount >= 0)
    && ((typeof candidate.cost.currency) === 'string')
    && (candidate.cost.currency !== '')
    && (candidate.usage !== undefined)
    && isFiniteNumber(candidate.usage.averageProcessors,)
    && isFiniteNumber(candidate.usage.highestProcessors,)
    && isFiniteNumber(candidate.usage.peakMemoryBytes,)
    && ((candidate.usage.memoryKills === undefined)
      || isFiniteNumber(candidate.usage.memoryKills,))
    && isFiniteNumber(candidate.setupSeconds,)
    && isFiniteNumber(candidate.commandSeconds,)
    && (candidate.size !== undefined)
    && isFiniteNumber(candidate.size.vcpus,)
    && Number.isInteger(candidate.size.vcpus,)
    && (candidate.size.vcpus >= 1)
    && ((candidate.size.memoryGiB === undefined)
      || (isFiniteNumber(candidate.size.memoryGiB,)
        && (candidate.size.memoryGiB > 0)));
}

/**
 Groups the usable records of one currency by processor count and takes each
 size's medians.

 @param records - records already filtered to usable ones of one currency

 @returns one observation per processor count, in ascending processor order
 */
function observationsOf(records: readonly RunRecord[],): readonly SizeObservation[] {
  /**
   Records grouped by their recorded processor count.
   */
  const grouped = new Map<number, RunRecord[]>();
  for (const record of records) {
    /**
     Processor count this record ran at.
     */
    const vcpus = record.size?.vcpus;
    if (vcpus === undefined)
      continue;
    /**
     Records already grouped under this count.
     */
    const list = grouped.get(vcpus,);
    if (list === undefined)
      grouped.set(vcpus, [record,]);
    else
      list.push(record,);
  }
  return [...grouped.entries()]
    .toSorted(function byVcpus([left,], [right,],) {
      return left - right;
    },)
    .map(function observe([vcpus, list,],): SizeObservation {
      return {
        medianAverageProcessors: medianOf(list.map(function averageOf(record,) {
          return record.usage.averageProcessors;
        },),),
        medianCost: medianOf(list.map(function costOf(record,) {
          return record.cost?.amount ?? 0;
        },),),
        medianDurationSeconds: medianOf(list.map(function timeOf(record,) {
          return record.setupSeconds + record.commandSeconds;
        },),),
        medianHighestProcessors: medianOf(list.map(function highestOf(record,) {
          return record.usage.highestProcessors;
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
 */
function cheapestObservation(observations: readonly SizeObservation[],): SizeObservation {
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
  return near.toSorted(function fasterFirst(left, right,) {
    if (left.medianDurationSeconds !== right.medianDurationSeconds)
      return left.medianDurationSeconds - right.medianDurationSeconds;
    if (left.medianCost !== right.medianCost)
      return left.medianCost - right.medianCost;
    return left.vcpus - right.vcpus;
  },)[0] ?? observations[0] ?? {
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
 */
function offeredVcpusOf(providerSizes: readonly ProviderSize[],): readonly number[] {
  /**
   Distinct offered processor counts, filtered and sorted.
   */
  const offered = new Set<number>();
  for (const size of providerSizes) {
    if (Number.isInteger(size.vcpus,) && (size.vcpus >= MINIMUM_CHOSEN_VCPUS))
      offered.add(size.vcpus,);
  }
  return [...offered].toSorted(function ascending(left, right,) {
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
 */
function offeredTarget({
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
 */
function neighbourWasNoBetter({
  chosen,
  neighbour,
}: {
  readonly chosen: SizeObservation;
  readonly neighbour: SizeObservation | undefined;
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
 recorded size already had, the highest measured peak plus headroom, and a bump
 above any run that lost a process to the memory killer.

 @param chosen - records of the chosen size, empty when none matched

 @param records - usable records the choice rests on

 @returns memory floor in whole gibibytes
 */
function memoryFloorOf({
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
    return (record.size?.memoryGiB === undefined) ? [] : [record.size.memoryGiB];
  },),);
  /**
   Highest measured memory peak in bytes across the records.
   */
  const peakBytes = records.reduce(function highestPeak(best, record,) {
    return Math.max(best, record.usage.peakMemoryBytes,);
  }, 0,);
  /**
   Peak memory plus headroom, rounded up to whole gibibytes.
   */
  const peakFloor = Math.ceil(
    (peakBytes / BYTES_PER_GIBIBYTE) * (1 + MEMORY_HEADROOM_SHARE),
  );
  /**
   Memory of any run that lost a process to the memory killer, plus growth.
   */
  const killFloor = records.reduce(function highestKillFloor(best, record,) {
    if (record.usage.memoryKills < 1)
      return best;
    /**
     Memory that killed run's machine had, or its peak when not recorded.
     */
    const had = record.size?.memoryGiB
      ?? Math.ceil(record.usage.peakMemoryBytes / BYTES_PER_GIBIBYTE);
    return Math.max(best, had + MEMORY_AFTER_KILL_GROWTH_GIB,);
  }, 0,);
  return Math.ceil(Math.max(
    recordedMemory,
    peakFloor,
    killFloor,
    MINIMUM_CHOSEN_MEMORY_GIB,
  ),);
}

/**
 Builds the one plain line saying which size was taken, why, and how to name
 another.

 @param choice - numbers and reason of the choice

 @param chosen - cheapest observation, absent for no history

 @param currency - currency the costs were stated in, empty when no history

 @param memoryReason - why memory is above the ratio floor, empty when it is not

 @returns one line without its trailing newline
 */
function choiceLineOf({
  chosen,
  choice,
  currency,
  memoryReason,
}: {
  readonly chosen?: SizeObservation;
  readonly choice: RunSizeChoice;
  readonly currency: string;
  readonly memoryReason: string;
},): string {
  /**
   Clause saying how the caller names another size.
   */
  const nameAnother = 'pass --vcpus and --memory to name another size';
  if ((choice.reason === 'no-history') || (chosen === undefined)) {
    return `mvm: no successful measured run of this job with a cost is recorded, so taking the default ${String(choice.vcpus,)} vCPUs and ${String(choice.memoryGiB,)} GiB; ${nameAnother}`;
  }
  /**
   Cost clause with the median and the run count it rests on.
   */
  const costClause = `median cost ${
    formatAmount(chosen.medianCost,)
  } ${currency} over ${String(chosen.records.length,)} run${
    (chosen.records.length === 1) ? '' : 's'
  } (setup included), median whole-run time ${
    chosen.medianDurationSeconds.toFixed(2,)
  } s`;
  /**
   Clause saying why the processor count moved or stayed.
   */
  let processorClause = `the cheapest recorded size`;
  if (choice.reason === 'smaller-neighbour') {
    processorClause = `the cheapest recorded size had at most half its processors busy at the highest (highest median ${chosen.medianHighestProcessors.toFixed(2,)} of ${String(chosen.vcpus,)}), so trying half`;
  }
  else if (choice.reason === 'larger-neighbour') {
    processorClause = `the cheapest recorded size kept nearly all its processors busy on average (median ${chosen.medianAverageProcessors.toFixed(2,)} of ${String(chosen.vcpus,)}), so trying double`;
  }
  return `mvm: taking ${String(choice.vcpus,)} vCPUs and ${String(choice.memoryGiB,)} GiB because ${processorClause}: ${costClause}${memoryReason}; ${nameAnother}`;
}

/**
 Formats a cost amount for the line, keeping small amounts readable.

 @param amount - cost amount

 @returns formatted number
 */
function formatAmount(amount: number,): string {
  return amount > 0 && amount < 0.01 ? amount.toFixed(6,) : amount.toFixed(4,);
}

//endregion Helpers

//region Choice

/**
 Chooses one size from a job's run records and the provider's offered sizes.

 The choice is pure: the same records and catalogue always answer the same
 size. A missing or empty history returns today's default floors; failed runs
 and costs in another currency are ignored; records of one size use medians;
 nearly equal costs prefer the faster size; a cheap size leaving at least half
 its processors idle tries half, one keeping nearly all busy tries double, and a
 neighbour already tried at no better cost is not tried again.

 @param currency - currency the caller compares in, or omitted for the newest usable record's

 @param providerSizes - sizes the provider offers, empty when it has no fixed list

 @param records - the job's records, newest first

 @returns the chosen size, its reason and its plain line

 @example
 ```ts
 const choice = chooseSizeFromRunRecords({ records: [], providerSizes: [] });
 ```
 */
export function chooseSizeFromRunRecords({
  currency,
  providerSizes = [],
  records,
}: {
  readonly currency?: string;
  readonly providerSizes?: readonly ProviderSize[];
  readonly records: readonly RunRecord[];
},): RunSizeChoice {
  /**
   Records that succeeded, were measured and stated a cost.
   */
  const usable = records.filter(isUsableRunRecord,);
  /**
   Currency compared in: the caller's, else the newest usable record's.
   */
  const usedCurrency = currency ?? usable[0]?.cost?.currency ?? '';
  /**
   Usable records stated in that currency.
   */
  const inCurrency = (usedCurrency === '')
    ? []
    : usable.filter(function sameCurrency(record,) {
      return record.cost?.currency === usedCurrency;
    },);
  if (inCurrency.length === 0) {
    /**
     Default choice used when no usable record is known.
     */
    const fallback: RunSizeChoice = {
      line: '',
      memoryGiB: DEFAULT_FLOOR_MEMORY_GIB,
      reason: 'no-history',
      vcpus: DEFAULT_FLOOR_VCPUS,
    };
    return {
      ...fallback,
      line: choiceLineOf({
        choice: fallback,
        currency: '',
        memoryReason: '',
      },),
    };
  }
  /**
   One observation per observed processor count.
   */
  const observations = observationsOf(inCurrency,);
  /**
   Cheapest observation, the base of the next choice.
   */
  const chosen = cheapestObservation(observations,);
  /**
   Observations by processor count for neighbour tests.
   */
  const byVcpus = new Map(observations.map(function pair(item,) {
    return [item.vcpus, item,] as const;
  },),);
  /**
   Offered processor counts the provider's list states.
   */
  const offered = offeredVcpusOf(providerSizes,);
  /**
   Largest processor count the provider list offers, when it states any.
   */
  const maximumOffered = offered.at(-1,);
  /**
   Reason and processor count selected by the neighbour rule.
   */
  const selected: {
    readonly reason: SizeChoiceReason;
    readonly vcpus: number;
  } = (() => {
    /**
     Whether at most half of the cheapest size's processors were ever busy.
     */
    const underused = (chosen.medianHighestProcessors
      <= (chosen.vcpus * SMALLER_SIZE_HIGHEST_SHARE))
      && (chosen.vcpus > MINIMUM_CHOSEN_VCPUS);
    if (underused) {
      /**
       Half the cheapest count, never below the chosen minimum.
       */
      const wanted = Math.max(
        MINIMUM_CHOSEN_VCPUS,
        Math.floor(chosen.vcpus / 2,),
      );
      /**
       Half mapped onto the provider's own offered counts.
       */
      const target = offeredTarget({
        offered,
        wanted,
      },);
      if ((target < chosen.vcpus) && (!neighbourWasNoBetter({
        chosen,
        neighbour: byVcpus.get(target,),
      },)))
        return {
          reason: 'smaller-neighbour',
          vcpus: target,
        };
    }
    /**
     Whether the cheapest size kept nearly all its processors busy on average.
     */
    const saturated = chosen.medianAverageProcessors
      >= (chosen.vcpus * LARGER_SIZE_AVERAGE_SHARE);
    if (saturated) {
      /**
       Double the cheapest count, never above the provider's largest offered.
       */
      const wanted = chosen.vcpus * 2;
      /**
       Target clamped to the provider's maximum before mapping to its list.
       */
      const capped = (maximumOffered === undefined)
        ? wanted
        : Math.min(wanted, maximumOffered);
      /**
       Wanted count mapped onto the provider's offered counts.
       */
      const targetCandidate = (offered.length === 0)
        ? capped
        : (offered.find(function atLeast(count,) {
          return count >= capped;
        },) ?? maximumOffered ?? capped);
      /**
       Target, never below the cheapest size.
       */
      const target = Math.max(chosen.vcpus, targetCandidate,);
      if ((target > chosen.vcpus) && (!neighbourWasNoBetter({
        chosen,
        neighbour: byVcpus.get(target,),
      },)))
        return {
          reason: 'larger-neighbour',
          vcpus: target,
        };
    }
    return {
      reason: 'cheapest-record',
      vcpus: chosen.vcpus,
    };
  })();
  /**
   Records the chosen processor count was observed at.
   */
  const chosenRecords = byVcpus.get(selected.vcpus,)?.records ?? chosen.records;
  /**
   Memory floor the selected size asks for.
   */
  const memoryGiB = memoryFloorOf({
    chosen: chosenRecords,
    records: inCurrency,
  },);
  /**
   Memory the chosen size's machines were made with, median when several differed.
   */
  const recordedMemory = medianOf(chosenRecords.flatMap(function memoryOf(record,) {
    return (record.size?.memoryGiB === undefined) ? [] : [record.size.memoryGiB];
  },),);
  /**
   Highest measured peak in gibibytes, for the line.
   */
  const peakGiB = inCurrency.reduce(function highestPeak(best, record,) {
    return Math.max(best, record.usage.peakMemoryBytes,);
  }, 0,) / BYTES_PER_GIBIBYTE;
  /**
   Whether any usable record lost a process to the memory killer.
   */
  const lostToMemory = inCurrency.some(function killed(record,) {
    return record.usage.memoryKills >= 1;
  },);
  /**
   Memory explanation clause, empty when the chosen size's own memory was enough.
   */
  const memoryReason = (memoryGiB <= recordedMemory)
    ? ''
    : `, memory raised to ${String(memoryGiB,)} GiB to clear the highest measured peak ${peakGiB.toFixed(2,)} GiB with headroom${
      (lostToMemory) ? ' and above the run that lost a process to the memory killer' : ''
    }`;
  /**
   Choice before its line is built.
   */
  const choice: RunSizeChoice = {
    line: '',
    memoryGiB,
    reason: selected.reason,
    vcpus: selected.vcpus,
  };
  return {
    ...choice,
    line: choiceLineOf({
      chosen,
      choice,
      currency: usedCurrency,
      memoryReason,
    },),
  };
}

//endregion Choice
