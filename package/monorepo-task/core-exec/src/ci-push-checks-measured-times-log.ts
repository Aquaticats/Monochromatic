/**
 Reads the measured-time lines of a job log.

 @module
 */

import { MEASURED_TIME_LISTS, } from './ci-push-checks-measured-time.ts';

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
    if (tokenAt < 0) continue;
    /**
     The list name, item and milliseconds after it.
     */
    const words = rawLine.slice(tokenAt + MEASURED_TOKEN.length,)
      .trim()
      .split(' ',);
    /**
     The list name.
     */
    const list = words[0];
    /**
     The item.
     */
    const item = words[1];
    /**
     The measured time.
     */
    const measure = words[2];
    if ((list === undefined) || (item === undefined) || (measure === undefined) || (measure === '')
      || (!Number.isSafeInteger(Number(measure,),)) || (!LIST_NAMES.includes(list,))) continue;
    /**
     The table of this list.
     */
    const table = tables.get(list,) ?? new Map<string, number>();
    table.set(item, Number(measure,),);
    tables.set(list, table,);
  }
  return tables;
}
