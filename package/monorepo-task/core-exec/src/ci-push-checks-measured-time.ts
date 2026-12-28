/**
 Prints the one measured-time line a push-check job ends an item with, and warns when the item took far longer than its
 list said.

 @module
 */

import config from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };
import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';

/**
 The list names measured-time lines carry.
 */
export const MEASURED_TIME_LISTS: Readonly<Record<'packageTests' | 'packageTestFiles' | 'rustTests' | 'rustLint' | 'closurePackages', string>> = {
  packageTests: config.lists
    .packageTests
    .name,
  packageTestFiles: config.lists
    .packageTestFiles
    .name,
  rustTests: config.lists
    .rustTests
    .name,
  rustLint: config.lists
    .rustLint
    .name,
  closurePackages: config.lists
    .closurePackages
    .name,
};

/**
 The warning thresholds: twice the listed time and five minutes beyond it.
 */
export const MEASURED_TIME_WARNING: Readonly<{
  ratio: number;
  excessMilliseconds: number
}> = config.warning;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 A time as a job's line prints it: seconds with one decimal and their unit.

 @param milliseconds - the measured time

 @returns the text

 @example
 ```ts
 secondsTextOf(1_250); // '1.3 s'
 ```
 */
export function secondsTextOf(milliseconds: number,): string {
  return `${(milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,)} s`;
}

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
  return `::warning::${item}: listed ${secondsTextOf(listedMilliseconds,)}, measured ${secondsTextOf(measuredMilliseconds,)}, far longer than its list said`;
}

/**
 The word a measured-time line ends with when its task was stopped at its limit.
 */
export const MEASURED_TIME_STOPPED_WORD = 'stopped';

/**
 The word a measured-time line ends with when it was measured on a Namespace machine, whose time does not renew a GitHub
 machine's list.
 */
export const MEASURED_TIME_NAMESPACE_WORD = 'namespace';

/**
 Prints an item's measured-time line when it passed, or its stopped line when its task reached its limit, and warns when
 it took far longer than its list said.

 @param list - the list name

 @param item - the item the line names

 @param milliseconds - the time the item took

 @param listedMilliseconds - the time the list holds

 @param passed - whether the item passed

 @param stoppedAtMilliseconds - the task limit that stopped the item, left out when the task ended by itself

 @param runnerName - the runner the item ran on, from the environment when left out

 @internal
 */
export function reportMeasuredTime({
  list,
  item,
  milliseconds,
  listedMilliseconds,
  passed,
  stoppedAtMilliseconds,
  runnerName = process.env
    .RUNNER_NAME
    ?? '',
}: {
  readonly list: string;
  readonly item: string;
  readonly milliseconds: number;
  readonly listedMilliseconds: number;
  readonly passed: boolean;
  readonly stoppedAtMilliseconds?: number;
  readonly runnerName?: string;
},): void {
  /**
   The word naming a Namespace machine, empty for a GitHub machine.
   */
  const machineWord = runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,) ? ` ${MEASURED_TIME_NAMESPACE_WORD}` : '';
  if (stoppedAtMilliseconds !== undefined) {
    console.log(`measured-time ${list} ${item} ${String(stoppedAtMilliseconds)} ${MEASURED_TIME_STOPPED_WORD}${machineWord}`,);
  }
  else if (passed) console.log(`measured-time ${list} ${item} ${String(milliseconds)}${machineWord}`,);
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
