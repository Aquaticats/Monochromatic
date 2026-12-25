/**
 Reading a job's own run records and asking the pure size choice what size a
 rented machine should be asked for, treating every failure of reading as no
 history.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { RunJob, } from './job.ts';
import { readRunRecordsForJob, } from './run-record-store.ts';
import {
  chooseSizeFromRunRecords,
  isUsableRunRecord,
} from './size-choice-from-run-records.ts';
import type {
  ProviderSize,
  RunSizeChoice,
} from './run-size-choice-types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Reading

/**
 Reads the provider's offered sizes, treating a refusal as no fixed catalogue so
 a missing provider listing never breaks the size choice.

 @param providerSizesOf - reads the provider's offered sizes

 @returns offered sizes, or an empty list when they could not be read
 */
async function providerSizesOrNone(
  providerSizesOf: () => Promise<readonly ProviderSize[]>,
): Promise<readonly ProviderSize[]> {
  try {
    return await providerSizesOf();
  }
  catch (error: unknown) {
    tagged({
      tag: providerSizesOrNone.name,
      l,
    },)
      .debug(`could not read the provider's sizes for the choice: ${caughtValueText(error,)}`,);
    return [];
  }
}

//endregion Reading

//region Choice

/**
 Chooses the size a rented run asks for from the job's saved records.

 A job that cannot be named, a missing record file, a malformed file and a
 foreign file all answer the default floors without failing the run. Provider
 sizes are read only when a usable record exists, so a first run asks no
 provider catalogue it would not otherwise ask.

 @param currency - currency to compare costs in, when the caller knows it

 @param job - job whose records are read, absent when it could not be named

 @param providerSizesOf - reads the provider's offered sizes, absent when it has no fixed list

 @returns the chosen size, its reason and its plain line

 @example
 ```ts
 const choice = await chooseSizeForJobFromRunRecords({ job, providerSizesOf: async () => [] });
 ```
 */
export async function chooseSizeForJobFromRunRecords({
  currency,
  job,
  providerSizesOf,
}: {
  readonly currency?: string;
  readonly job?: RunJob;
  readonly providerSizesOf?: () => Promise<readonly ProviderSize[]>;
},): Promise<RunSizeChoice> {
  if (job === undefined) {
    return chooseSizeFromRunRecords({
      ...((currency === undefined) ? {} : { currency, }),
      records: [],
    },);
  }
  /**
   Records kept for this job, empty on any reading failure.
   */
  const records = await readRunRecordsForJob({ job, },);
  /**
   Whether any record can contribute to a choice.
   */
  const hasUsable = records.some(function usable(record,) {
    return isUsableRunRecord(record,);
  },);
  /**
   Provider sizes, read only when a usable record makes them matter.
   */
  const providerSizes = (hasUsable && (providerSizesOf !== undefined))
    ? await providerSizesOrNone(providerSizesOf,)
    : [];
  return chooseSizeFromRunRecords({
    ...((currency === undefined) ? {} : { currency, }),
    providerSizes,
    records,
  },);
}

//endregion Choice
