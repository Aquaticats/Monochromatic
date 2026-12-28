/**
 Reads the measured-time lines of a job log.

 @module
 */

import {
  MEASURED_TIME_LISTS,
  MEASURED_TIME_NAMESPACE_WORD,
  MEASURED_TIME_STOPPED_WORD,
} from './ci-push-checks-measured-time.ts';

/**
 The word that starts a measured-time line.
 */
const MEASURED_TOKEN = 'measured-time ';

/**
 The list names a measured-time line may carry.
 */
const LIST_NAMES: readonly string[] = Object.values(MEASURED_TIME_LISTS,);

/**
 Reads every measured time one job log holds, by list name and item.

 @param text - the job log

 @returns the times by list name and item

 @internal
 */
export function measurementsOfLog({ text, }: { readonly text: string; },): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The times by list name and item.
   */
  const tables = new Map<string, Map<string, number>>();
  for (const rawLine of text.split('\n',)) {
    /**
     Where the measured-time word ends.
     */
    const tokenAt = rawLine.indexOf(MEASURED_TOKEN,);
    if (tokenAt === (-1)) continue;
    /**
     The list name, item and milliseconds after it.
     */
    const words = rawLine.slice(tokenAt + MEASURED_TOKEN.length,)
      .trim()
      .split(' ',);
    /**
     The list name, item and milliseconds.
     */
    const [list, item, measure, marker,] = words;
    if ((list === undefined) || (item === undefined)
      || (measure === undefined)
      || (measure === '')
      || (!Number.isSafeInteger(Number(measure,),))
      || (!LIST_NAMES.includes(list,))
      || (marker === MEASURED_TIME_STOPPED_WORD)
      || (marker === MEASURED_TIME_NAMESPACE_WORD)) continue;
    /**
     The table of this list.
     */
    const table = tables.get(list,) ?? new Map<string, number>();
    table.set(
      item,
      Number(measure,),
    );
    tables.set(
      list,
      table,
    );
  }
  return tables;
}

/**
 Reads every task a job log says was stopped at its limit, by list name and item.

 @param text - the job log

 @returns the task limit that stopped each item, by list name and item

 @internal
 */
export function stoppedMeasurementsOfLog({ text, }: { readonly text: string; },): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The stopped items by list name and item.
   */
  const tables = new Map<string, Map<string, number>>();
  for (const rawLine of text.split('\n',)) {
    /**
     Where the measured-time word ends.
     */
    const tokenAt = rawLine.indexOf(MEASURED_TOKEN,);
    if (tokenAt === (-1)) continue;
    /**
     The list name, item, limit and stopped word after it.
     */
    const words = rawLine.slice(tokenAt + MEASURED_TOKEN.length,)
      .trim()
      .split(' ',);
    /**
     The list name, item, limit and stopped word.
     */
    const [list, item, limitText, stoppedWord, namespaceWord,] = words;
    if ((list === undefined) || (item === undefined)
      || (limitText === undefined)
      || (limitText === '')
      || (!Number.isSafeInteger(Number(limitText,),))
      || (!LIST_NAMES.includes(list,))
      || (stoppedWord !== MEASURED_TIME_STOPPED_WORD)
      || (namespaceWord === MEASURED_TIME_NAMESPACE_WORD)) continue;
    /**
     The stopped items of this list.
     */
    const table = tables.get(list,) ?? new Map<string, number>();
    table.set(
      item,
      Number(limitText,),
    );
    tables.set(
      list,
      table,
    );
  }
  return tables;
}
