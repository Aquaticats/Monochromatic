/**
 Record one scenario's failed samples and its report, in the order the scenarios ran.
 */

import type {
  SampleFailure,
  ScenarioMeasurement,
  ScenarioReport,
} from './native-perf-measure.ts';

/**
 Failed samples of every scenario, in the order they ran.
 */
const failures: SampleFailure[] = [];

/**
 Report of every scenario that had a successful sample on both sides.
 */
const report: ScenarioReport[] = [];

/**
 Keep a scenario's failed samples and its report, in the order the scenarios ran.

 @param measurement - what one scenario measured

 @example
 ```ts
 record();
 ```
 */
export function record(measurement: ScenarioMeasurement): void {
  failures.push(...measurement.failures);
  if (measurement.entry !== undefined) {
    report.push(measurement.entry);
  }
}

/**
 The failed samples and reports recorded so far.

 @returns the failed samples and the reports, in the order the scenarios ran

 @example
 ```ts
 recorded();
 ```
 */
export function recorded(): {
  readonly failures: readonly SampleFailure[];
  readonly report: readonly ScenarioReport[];
} {
  return {
    failures,
    report,
  };
}
