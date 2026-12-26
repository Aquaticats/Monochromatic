/**
 Prints the one measured-time line a push-check job ends an item with, and warns when the item took far longer than its
 list said.

 @module
 */

import config from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };

/**
 The list names measured-time lines carry.
 */
export const MEASURED_TIME_LISTS: Readonly<Record<'packageTests' | 'packageTestFiles' | 'rustTests' | 'rustLint' | 'closurePackages', string>> = config.lists;

/**
 The warning thresholds: twice the listed time and five minutes beyond it.
 */
export const MEASURED_TIME_WARNING: Readonly<{
  ratio: number;
  excessMilliseconds: number
}> = config.warning;

/**
 The warning for an item that took far longer than its list said, or the empty string when it did not.

 @param item - the item the line names

 @param listedMilliseconds - the time the list holds

 @param measuredMilliseconds - the time the item took

 @returns the `::warning::` line, or the empty string

 @internal
 */
export function farLongerThanListedWarning({
  item,
  listedMilliseconds,
  measuredMilliseconds,
}: {
  readonly item: string;
  readonly listedMilliseconds: number;
  readonly measuredMilliseconds: number;
},): string {
  if ((listedMilliseconds <= 0)
    || (measuredMilliseconds <= (listedMilliseconds * MEASURED_TIME_WARNING.ratio))
    || ((measuredMilliseconds - listedMilliseconds) <= MEASURED_TIME_WARNING.excessMilliseconds)) return '';
  return `::warning::${item}: listed ${(listedMilliseconds / config.millisecondsPerSecond).toFixed(1,)} s, measured ${(measuredMilliseconds / config.millisecondsPerSecond).toFixed(1,)} s, far longer than its list said`;
}

/**
 Prints an item's measured-time line when it passed, and warns when it took far longer than its list said.

 @param list - the list name

 @param item - the item the line names

 @param milliseconds - the time the item took

 @param listedMilliseconds - the time the list holds

 @param passed - whether the item passed

 @internal
 */
export function reportMeasuredTime({
  list,
  item,
  milliseconds,
  listedMilliseconds,
  passed,
}: {
  readonly list: string;
  readonly item: string;
  readonly milliseconds: number;
  readonly listedMilliseconds: number;
  readonly passed: boolean;
},): void {
  if (passed) console.log(`measured-time ${list} ${item} ${String(milliseconds)}`,);
  /**
   The warning for this item, empty when it is not long.
   */
  const warning = farLongerThanListedWarning({
    item,
    listedMilliseconds,
    measuredMilliseconds: milliseconds,
  },);
  if (warning !== '') console.error(warning,);
}
