/**
 What one finished whole run of the push checks measured, by list.

 Each parser fills only the lists whose jobs the run log holds. A package, crate, suite or task that failed or was not
 looked at is absent, so no red time is ever a measurement.
 */

/**
 Measured milliseconds by package, crate, suite or task key.
 */
export type MeasuredTimeValues = ReadonlyMap<string, number>;

/**
 Measured milliseconds by package folder and by test file relative to it.
 */
export type MeasuredFileTimeValues = ReadonlyMap<string, ReadonlyMap<string, number>>;

/**
 One run's measurements, one map for each list that holds measured times.
 */
export type RunMeasurements = {
  /**
   The builds and tests of each TypeScript package.
   */
  readonly testedPackageMilliseconds: MeasuredTimeValues;
  /**
   Each unit test file of a package.
   */
  readonly testedPackageFileMilliseconds: MeasuredFileTimeValues;
  /**
   Each Rust crate's test with its window test.
   */
  readonly rustCrateTestMilliseconds: MeasuredTimeValues;
  /**
   Each crate's Clippy and rustfmt check.
   */
  readonly rustLintMilliseconds: MeasuredTimeValues;
  /**
   Each browser suite's builds and tests.
   */
  readonly browserSuiteMilliseconds: MeasuredTimeValues;
  /**
   Each container test task.
   */
  readonly containerTestMilliseconds: MeasuredTimeValues;
  /**
   Each fuzz task.
   */
  readonly fuzzTaskMilliseconds: MeasuredTimeValues;
  /**
   Each Android host check task.
   */
  readonly androidAppMilliseconds: MeasuredTimeValues;
  /**
   The Kotlin linter's own test, by its task address.
   */
  readonly androidLinterKotlinMilliseconds: MeasuredTimeValues;
  /**
   Each Rust package's closure rule check.
   */
  readonly closurePackageMilliseconds: MeasuredTimeValues;
};
