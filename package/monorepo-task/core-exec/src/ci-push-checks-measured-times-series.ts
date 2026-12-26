/**
 Collecting each list's measurements across the newest finished whole runs, newest run first.
 */

import { MEASUREMENTS_KEPT, } from './ci-push-checks-measured-times-measurements.ts';
import type { RunMeasurements, } from './ci-push-checks-measured-times-run-measurements.ts';

/**
 One series of measurements of a key, newest run first.
 */
export type SeriesByKey = Map<string, number[]>;

/**
 One series of measurements of a file, by package folder and file.
 */
export type NestedSeries = Map<string, Map<string, number[]>>;

/**
 The measurements of every list in a run, collected across runs.
 */
type CollectedSeries = {
  readonly testedPackageMilliseconds: SeriesByKey;
  readonly testedPackageFileMilliseconds: NestedSeries;
  readonly rustCrateTestMilliseconds: SeriesByKey;
  readonly rustLintMilliseconds: SeriesByKey;
  readonly browserSuiteMilliseconds: SeriesByKey;
  readonly containerTestMilliseconds: SeriesByKey;
  readonly fuzzTaskMilliseconds: SeriesByKey;
  readonly androidAppMilliseconds: SeriesByKey;
  readonly androidLinterKotlinMilliseconds: SeriesByKey;
  readonly closurePackageMilliseconds: SeriesByKey;
};

/**
 Adds one run's flat values to a series, keeping at most {@link MEASUREMENTS_KEPT} newest ones.

 @param series - the series to add to

 @param values - the run's values

 @example
 ```ts
 collectFlatSeries(new Map(), new Map([['a', 1]]));
 ```
 */
function collectFlatSeries(series: SeriesByKey, values: ReadonlyMap<string, number>,): void {
  for (const [key, value,] of values) {
    /**
     The measurements of this key so far.
     */
    const held = series.get(key,)
      ?? [];
    if (held.length < MEASUREMENTS_KEPT) held.push(value,);
    series.set(
      key,
      held,
    );
  }
}

/**
 The measurement series of every list across the runs given, newest run first.

 @param runMeasurements - each run's measurements, newest run first

 @returns the series by list

 @example
 ```ts
 collectedSeriesOf([measurementsOfRunLog({ text: '' })]);
 ```
 */
export function collectedSeriesOf(runMeasurements: readonly RunMeasurements[],): CollectedSeries {
  /**
   The series collected so far.
   */
  const collected: CollectedSeries = {
    testedPackageMilliseconds: new Map(),
    testedPackageFileMilliseconds: new Map(),
    rustCrateTestMilliseconds: new Map(),
    rustLintMilliseconds: new Map(),
    browserSuiteMilliseconds: new Map(),
    containerTestMilliseconds: new Map(),
    fuzzTaskMilliseconds: new Map(),
    androidAppMilliseconds: new Map(),
    androidLinterKotlinMilliseconds: new Map(),
    closurePackageMilliseconds: new Map(),
  };
  for (const run of runMeasurements) {
    collectFlatSeries(
      collected.testedPackageMilliseconds,
      run.testedPackageMilliseconds,
    );
    for (const [folder, files,] of run.testedPackageFileMilliseconds) {
      /**
       This folder's file series.
       */
      const held = collected.testedPackageFileMilliseconds.get(folder,)
        ?? new Map<string, number[]>();
      collected.testedPackageFileMilliseconds.set(
        folder,
        held,
      );
      for (const [file, milliseconds,] of files) {
        /**
         This file's measurements so far.
         */
        const series = held.get(file,)
          ?? [];
        if (series.length < MEASUREMENTS_KEPT) series.push(milliseconds,);
        held.set(
          file,
          series,
        );
      }
    }
    collectFlatSeries(
      collected.rustCrateTestMilliseconds,
      run.rustCrateTestMilliseconds,
    );
    collectFlatSeries(
      collected.rustLintMilliseconds,
      run.rustLintMilliseconds,
    );
    collectFlatSeries(
      collected.browserSuiteMilliseconds,
      run.browserSuiteMilliseconds,
    );
    collectFlatSeries(
      collected.containerTestMilliseconds,
      run.containerTestMilliseconds,
    );
    collectFlatSeries(
      collected.fuzzTaskMilliseconds,
      run.fuzzTaskMilliseconds,
    );
    collectFlatSeries(
      collected.androidAppMilliseconds,
      run.androidAppMilliseconds,
    );
    collectFlatSeries(
      collected.androidLinterKotlinMilliseconds,
      run.androidLinterKotlinMilliseconds,
    );
    collectFlatSeries(
      collected.closurePackageMilliseconds,
      run.closurePackageMilliseconds,
    );
  }
  return collected;
}
