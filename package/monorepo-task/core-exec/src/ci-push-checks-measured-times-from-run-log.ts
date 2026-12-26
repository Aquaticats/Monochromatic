/**
 Reading every list's measurements from the full job-log text of one finished whole run.

 The run's log from `gh run view --log` prefixes each line with its job display name, so each parser reads only the jobs of
 its check. A list whose jobs are absent from the run keeps an empty map.

 @module
 */

import {
  androidAppMeasurementsOfLog,
} from './ci-push-checks-android-app-times-from-log.ts';
import {
  closurePackageMeasurementsOfLog,
} from './ci-push-checks-closure-package-times-from-log.ts';
import {
  logEntriesOfText,
} from './ci-push-checks-measured-times-log-lines.ts';
import type { RunMeasurements, } from './ci-push-checks-measured-times-run-measurements.ts';
import {
  rustLintMeasurementsOfLog,
} from './ci-push-checks-rust-lint-times-from-log.ts';
import {
  rustTestsMeasurementsOfLog,
} from './ci-push-checks-rust-tests-times-from-log.ts';
import {
  taskTimesOfLog,
} from './ci-push-checks-task-times-from-log.ts';
import {
  packageTestsMeasurementsOfLog,
} from './ci-push-checks-tested-package-times-from-log.ts';

/**
 Everything one finished whole run measured.

 @param text - the run's full log text

 @returns one map for each list

 @example
 ```ts
 measurementsOfRunLog({ text: '' });
 ```
 */
export function measurementsOfRunLog({ text, }: { readonly text: string; },): RunMeasurements {
  /**
   The log's lines, split into job, moment and message.
   */
  const entries = logEntriesOfText({ text, },);
  /**
   The package-tests job's package and file times.
   */
  const packageTests = packageTestsMeasurementsOfLog({ entries, },);
  /**
   The Android app job's task times.
   */
  const android = androidAppMeasurementsOfLog({ entries, },);
  return {
    testedPackageMilliseconds: packageTests.packageMilliseconds,
    testedPackageFileMilliseconds: packageTests.fileMilliseconds,
    rustCrateTestMilliseconds: rustTestsMeasurementsOfLog({ entries, },),
    rustLintMilliseconds: rustLintMeasurementsOfLog({ entries, },),
    browserSuiteMilliseconds: taskTimesOfLog({
      entries,
      jobPrefix: 'browser tests ',
      timeLineName: 'package-time',
    },),
    containerTestMilliseconds: taskTimesOfLog({
      entries,
      jobPrefix: 'container tests ',
      timeLineName: 'container-test-time',
    },),
    fuzzTaskMilliseconds: taskTimesOfLog({
      entries,
      jobPrefix: 'fuzz runs ',
      timeLineName: 'fuzz-task-time',
    },),
    androidAppMilliseconds: android.taskMilliseconds,
    androidLinterKotlinMilliseconds: android.linterKotlinMilliseconds,
    closurePackageMilliseconds: closurePackageMeasurementsOfLog({ entries, },),
  };
}
