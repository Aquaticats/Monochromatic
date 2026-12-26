/**
 Renewing the committed measured-time data files from the measurements of the newest finished whole runs.

 Every key keeps up to three newest passed measurements from the runs, newest run first. The middle is written only when
 it moved from the committed value by more than the spread among those measurements. A key the list does not hold yet
 is added when a passed run measured it; a key no passed run measured is left as it was, and even a key whose package
 left the tree keeps its number so no removal has to be guessed from logs.

 @module
 */

import {
  ANDROID_APP_TIMES_PATH,
  BROWSER_TESTS_TIMES_PATH,
  CLOSURE_PACKAGE_TIMES_PATH,
  CONTAINER_TESTS_TIMES_PATH,
  FUZZ_TASK_TIMES_PATH,
  type RenewedMeasuredTimeFile,
  RUST_LINT_TIMES_PATH,
  RUST_TESTS_TIMES_PATH,
  TESTED_PACKAGE_FILE_TIMES_PATH,
  TESTED_PACKAGE_TIMES_PATH,
} from './ci-push-checks-measured-times-change.ts';
import type { RunMeasurements, } from './ci-push-checks-measured-times-run-measurements.ts';
import { collectedSeriesOf, } from './ci-push-checks-measured-times-series.ts';
import {
  renewAndroidFile,
  renewJsonTable,
  renewNestedJsonTable,
  renewTsTable,
} from './ci-push-checks-measured-times-tables-renewal.ts';

/**
 Renews every measured-time data file from the runs, returning only the files whose text changed.

 @param currentTexts - each data file's committed text, by repository-relative path

 @param runMeasurements - each finished run's measurements, newest run first

 @returns each changed file, with its old and new text and the numbers that moved

 @throws Error when a data file is missing or malformed

 @example
 ```ts
 renewedMeasuredTimeFiles({ currentTexts: new Map(), runMeasurements: [] });
 ```
 */
export function renewedMeasuredTimeFiles({
  currentTexts,
  runMeasurements,
}: {
  readonly currentTexts: ReadonlyMap<string, string>;
  readonly runMeasurements: readonly RunMeasurements[];
},): readonly RenewedMeasuredTimeFile[] {
  /**
   Each list's measurements across the runs.
   */
  const series = collectedSeriesOf(runMeasurements,);
  /**
   One data file's committed text.
   */
  function textOf(path: string,): string {
    /**
     The file's text.
     */
    const text = currentTexts.get(path,);
    if (text === undefined) throw new Error(`measured-time data file is missing: ${path}`,);
    return text;
  }
  /**
   Each changed file.
   */
  const files: RenewedMeasuredTimeFile[] = [];
  function add(file: RenewedMeasuredTimeFile | undefined,): void {
    if (file !== undefined) files.push(file,);
  }
  add(renewJsonTable({
    path: TESTED_PACKAGE_TIMES_PATH,
    text: textOf(TESTED_PACKAGE_TIMES_PATH,),
    series: series.testedPackageMilliseconds,
  },),);
  add(renewNestedJsonTable({
    path: TESTED_PACKAGE_FILE_TIMES_PATH,
    text: textOf(TESTED_PACKAGE_FILE_TIMES_PATH,),
    series: series.testedPackageFileMilliseconds,
  },),);
  add(renewTsTable({
    path: RUST_TESTS_TIMES_PATH,
    text: textOf(RUST_TESTS_TIMES_PATH,),
    tableName: 'CRATE_TEST_MILLISECONDS',
    series: series.rustCrateTestMilliseconds,
  },),);
  add(renewTsTable({
    path: RUST_LINT_TIMES_PATH,
    text: textOf(RUST_LINT_TIMES_PATH,),
    tableName: 'RUST_LINT_MILLISECONDS',
    series: series.rustLintMilliseconds,
  },),);
  add(renewJsonTable({
    path: BROWSER_TESTS_TIMES_PATH,
    text: textOf(BROWSER_TESTS_TIMES_PATH,),
    series: series.browserSuiteMilliseconds,
  },),);
  add(renewTsTable({
    path: CONTAINER_TESTS_TIMES_PATH,
    text: textOf(CONTAINER_TESTS_TIMES_PATH,),
    tableName: 'CONTAINER_TEST_MILLISECONDS',
    series: series.containerTestMilliseconds,
  },),);
  add(renewTsTable({
    path: FUZZ_TASK_TIMES_PATH,
    text: textOf(FUZZ_TASK_TIMES_PATH,),
    tableName: 'FUZZ_TASK_MILLISECONDS',
    series: series.fuzzTaskMilliseconds,
  },),);
  add(renewAndroidFile({
    text: textOf(ANDROID_APP_TIMES_PATH,),
    tableSeries: series.androidAppMilliseconds,
    linterSeries: series.androidLinterKotlinMilliseconds,
  },),);
  add(renewTsTable({
    path: CLOSURE_PACKAGE_TIMES_PATH,
    text: textOf(CLOSURE_PACKAGE_TIMES_PATH,),
    tableName: 'CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER',
    series: series.closurePackageMilliseconds,
  },),);
  return files;
}
