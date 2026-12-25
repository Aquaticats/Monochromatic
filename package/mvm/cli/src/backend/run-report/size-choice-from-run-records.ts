/**
 Choosing the size a rented machine is asked for from a job's own run records.

 The choice is one pure function every rented backend reads through the shared
 ephemeral-run and run-commit helpers, so no provider keeps a rule of its own.
 A caller's own number always wins; only a run that named neither processor
 count nor memory asks this module for a size.

 @module
 */

import type {
  ProviderSize,
  RunSizeChoice
} from './run-size-choice-types.ts';
import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS
} from '../size-request.ts';
import {
  LARGER_SIZE_AVERAGE_SHARE,
  SMALLER_SIZE_HIGHEST_SHARE,
} from './run-summary-lines.ts';
import type { RunRecord } from './run-record-store.ts';
import {
  BYTES_PER_GIBIBYTE,
  MINIMUM_CHOSEN_VCPUS,
  cheapestObservation,
  isRunThatRanOutOfMemory,
  isUsableRunRecord,
  medianOf,
  memoryFloorOf,
  neighbourWasNoBetter,
  observationsOf,
  offeredTarget,
  offeredVcpusOf,
  type SizeChoiceReason,
  type SizeObservation,
} from './size-choice-from-run-records-parts.ts';

export type {
  ProviderSize,
  RunSizeChoice
} from './run-size-choice-types.ts';
export {
  MEMORY_AFTER_KILL_FACTOR,
  MEMORY_HEADROOM_SHARE,
  MINIMUM_CHOSEN_VCPUS,
  NEARLY_EQUAL_COST_SHARE,
  isUsableRunRecord,
  medianOf,
  type SizeChoiceReason,
} from './size-choice-from-run-records-parts.ts';

/**
 Small cost amount below which the line prints more decimals, in the currency
 stated.
 */
const SMALL_AMOUNT = 0.01;

/**
 Decimals printed for a small cost amount.
 */
const SMALL_AMOUNT_DECIMALS = 6;

/**
 Decimals printed for a cost amount at or above the small threshold.
 */
const LARGE_AMOUNT_DECIMALS = 4;

/**
 Clause saying why the processor count moved or stayed.

 @param choice - reason of the choice

 @param chosen - cheapest observation

 @returns plain clause naming the reason
 */
function processorReasonOf({
  choice,
  chosen,
}: {
  readonly choice: RunSizeChoice;
  readonly chosen: SizeObservation;
}): string {
  if (choice.reason === 'smaller-neighbour') {
    return `the cheapest recorded size had at most half its processors busy at the highest (highest median ${chosen.medianHighestProcessors
      .toFixed(2,)} of ${String(chosen.vcpus,)}), so trying half`;
  }
  if (choice.reason === 'larger-neighbour') {
    return `the cheapest recorded size kept nearly all its processors busy on average (median ${chosen.medianAverageProcessors
      .toFixed(2,)} of ${String(chosen.vcpus,)}), so trying double`;
  }
  return 'the cheapest recorded size';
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
    return `mvm: no successful measured run of this job with a cost is recorded, so taking the default ${String(choice.vcpus,)} vCPUs and ${String(choice.memoryGiB,)} GiB${memoryReason}; ${nameAnother}`;
  }
  /**
   Cost clause with the median and the run count it rests on.
   */
  const costClause = `median cost ${
    formatAmount(chosen.medianCost,)
  } ${currency} over ${String(chosen.records
    .length,)} run${
    (chosen.records
      .length
      === 1) ? '' : 's'
  } (setup included), median whole-run time ${
    chosen.medianDurationSeconds
      .toFixed(2,)
  } s`;
  return `mvm: taking ${String(choice.vcpus,)} vCPUs and ${String(choice.memoryGiB,)} GiB because ${processorReasonOf({
    choice,
    chosen,
  })}: ${costClause}${memoryReason}; ${nameAnother}`;
}

/**
 Formats a cost amount for the line, keeping small amounts readable.

 @param amount - cost amount

 @returns formatted number
 */
function formatAmount(amount: number,): string {
  return ((amount > 0) && (amount < SMALL_AMOUNT))
    ? amount.toFixed(SMALL_AMOUNT_DECIMALS,)
    : amount.toFixed(LARGE_AMOUNT_DECIMALS,);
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
   Runs that lost a process to the memory killer, whether they succeeded or not.
   */
  const outOfMemory = records.filter(function ranOutOfMemory(record,) {
    return isRunThatRanOutOfMemory(record,);
  },);
  /**
   Records that succeeded, were measured and stated a cost.
   */
  const usable = records.filter(function usableRecord(record,) {
    return isUsableRunRecord(record,);
  },);
  /**
   Currency compared in: the caller's, else the newest usable record's.
   */
  const usedCurrency = currency
    ?? usable[0]
      ?.cost
      ?.currency
    ?? '';
  /**
   Usable records stated in that currency.
   */
  const inCurrency = (usedCurrency === '')
    ? []
    : usable.filter(function sameCurrency(record,) {
      return record.cost
        ?.currency
        === usedCurrency;
    },);
  if (inCurrency.length === 0) {
    /**
     Default choice used when no usable record is known.
     */
    const fallback: RunSizeChoice = {
      line: '',
      memoryGiB: Math.max(
        DEFAULT_FLOOR_MEMORY_GIB,
        memoryFloorOf({
          chosen: [],
          records: outOfMemory,
        },),
      ),
      reason: 'no-history',
      vcpus: DEFAULT_FLOOR_VCPUS,
    };
    return {
      ...fallback,
      line: choiceLineOf({
        choice: fallback,
        currency: '',
        memoryReason: (outOfMemory.length === 0)
          ? ''
          : ', with more memory than the run that lost a process to the memory killer',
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
    return [
      item.vcpus,
      item,
    ] as const;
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
   Reason and processor count the neighbour rule selects.

   @returns the selected reason and processor count
   */
  function selectedSizeOf(): {
    readonly reason: SizeChoiceReason;
    readonly vcpus: number;
  } {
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
      /**
       Neighbour already tried at the target size, when any.
       */
      const neighbour = byVcpus.get(target,);
      if ((target < chosen.vcpus) && (!neighbourWasNoBetter({
        chosen,
        ...((neighbour === undefined) ? {} : { neighbour, }),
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
        : Math.min(
          wanted,
          maximumOffered
        );
      /**
       Wanted count mapped onto the provider's offered counts.
       */
      const targetCandidate = (offered.length === 0)
        ? capped
        : (offered.find(function atLeast(count,) {
          return count >= capped;
        },) ?? maximumOffered
          ?? capped);
      /**
       Target, never below the cheapest size.
       */
      const target = Math.max(
        chosen.vcpus,
        targetCandidate,
      );
      /**
       Neighbour already tried at the target size, when any.
       */
      const neighbour = byVcpus.get(target,);
      if ((target > chosen.vcpus) && (!neighbourWasNoBetter({
        chosen,
        ...((neighbour === undefined) ? {} : { neighbour, }),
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
  }
  /**
   Selected reason and processor count.
   */
  const selected = selectedSizeOf();
  /**
   Records the chosen processor count was observed at.
   */
  const chosenRecords = byVcpus.get(selected.vcpus,)
    ?.records
    ?? chosen.records;
  /**
   Records that say something about the memory the job needs: the ones the choice
   rests on, and every run that ran out of it.
   */
  const memoryRecords = [
    ...inCurrency,
    ...outOfMemory,
  ];
  /**
   Memory floor the selected size asks for.
   */
  const memoryGiB = memoryFloorOf({
    chosen: chosenRecords,
    records: memoryRecords,
  },);
  /**
   Memory the chosen size's machines were made with, median when several differed.
   */
  const recordedMemory = medianOf(chosenRecords.flatMap(function memoryOf(record,) {
    /**
     Memory this record states, when any.
     */
    const recorded = record.size
      ?.memoryGiB;
    return (recorded === undefined) ? [] : [recorded];
  },),);
  /**
   Highest measured peak in gibibytes, for the line.
   */
  const peakGiB = memoryRecords.reduce(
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
  ) / BYTES_PER_GIBIBYTE;
  /**
   Whether any run lost a process to the memory killer.
   */
  const lostToMemory = outOfMemory.length > 0;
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
