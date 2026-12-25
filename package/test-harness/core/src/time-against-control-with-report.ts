/**
 The speed comparison of `@monochromatic-dev/test-harness-core-expect`, writing down what it measured.

 A comparison that only passes or fails tells nobody how near its bound it came,
 so every run of a test leaves its ratio in the log, and a bound can be set again from those lines.

 @module
 */

import {
  expectWithinTimesOfControl as expectWithinTimesOfControlSilently,
  type TimeAgainstControl,
  type TimeAgainstControlRequest,
} from '@monochromatic-dev/test-harness-core-expect/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger of the measured ratios.
 */
const loggerForSpeed = tagged({ tag: 'speed', },);

/**
 Writes the line of a comparison to the log.

 @param line - what was measured

 @example
 ```ts
 logTheRatio('the hook took 2.00 times the control',);
 ```
 */
function logTheRatio(line: string,): void {
  loggerForSpeed.info(line,);
}

/**
 Times a subject in turns with a control, logs what was measured and fails when the subject is over the bound.

 @param request - what is timed, the two sides, the bound and the turns

 @returns what was measured, when the bound holds

 @throws TimeAgainstControlError when the subject stays over the bound

 @example
 ```ts
 await expectWithinTimesOfControl({ what: 'the hook', subject, control, mostTimes: 3, });
 ```
 */
export async function expectWithinTimesOfControl(request: TimeAgainstControlRequest,): Promise<TimeAgainstControl> {
  return await expectWithinTimesOfControlSilently({
    report: logTheRatio,
    ...request,
  },);
}
