/**
 Comparing one run's check results with the recorded list of failed packages, and computing the list for the next run.

 A check that fails for a package that was not on the list is newly red; one that fails for a package on the list is
 already red and opens no issue; a package whose checks all pass after being on the list is recovered; a check that did
 not produce a verdict is unknown and enters no list.

 @module
 */

import {
  type ResultOutcome,
  resultOutcomeOf,
  verdictOf,
} from './daily-update-check-comparison.ts';
import type {
  CheckComparison,
  CheckResult,
} from './daily-update-package-check-types.ts';

/**
 One result with the outcome its own diagnostic gave it.
 */
type ResultWithOutcome = {
  /**
   The check result.
   */
  readonly result: CheckResult;
  /**
   What the result says about the package.
   */
  readonly outcome: ResultOutcome;
};

/**
 The package folder one result belongs to.

 @param result - the result

 @returns the package folder

 @example
 ```ts
 packageOfResult(result,);
 ```
 */
function packageOfResult(result: CheckResult,): string {
  /**
   The check the result belongs to.
   */
  const { check, } = result;
  return check.package;
}

/**
 Compares one run's check results with the list of packages whose checks failed in earlier runs.

 @param results - this run's results, one per selected check

 @param failedPackages - package folders on the list from earlier runs

 @returns the comparisons and the failed package list to write for the next run

 @example
 ```ts
 const {comparisons, failedPackages} = compareAfterUpdate({ results, failedPackages: [], });
 ```
 */
export function compareAfterUpdate({
  results,
  failedPackages,
}: {
  readonly results: readonly CheckResult[];
  readonly failedPackages: readonly string[];
},): {
  readonly comparisons: readonly CheckComparison[];
  readonly failedPackages: readonly string[];
} {
  /**
   Packages on the list from earlier runs.
   */
  const earlierFailed = new Set(failedPackages,);
  /**
   Each result's outcome.
   */
  const outcomes: readonly ResultWithOutcome[] = results.map(function outcomeOf(result,): ResultWithOutcome {
    return {
      result,
      outcome: resultOutcomeOf(result,),
    };
  },);
  /**
   Packages with at least one red check in this run.
   */
  const redPackages = new Set<string>();
  /**
   Packages whose checks all passed in this run.
   */
  const passedPackages = new Set<string>();
  /**
   Packages that had a check whose result was not a verdict.
   */
  const unknownPackages = new Set<string>();
  for (const entry of outcomes) {
    /**
     This result and its outcome.
     */
    const {
      result: entryResult,
      outcome: entryOutcome,
    } = entry;
    /**
     The package this result belongs to.
     */
    const packageDirectory = packageOfResult(entryResult,);
    if (entryOutcome.kind === 'red') redPackages.add(packageDirectory,);
    if (entryOutcome.kind === 'unknown') unknownPackages.add(packageDirectory,);
  }
  /**
   Package folders with a result in this run, once each.
   */
  const resultPackages = new Set<string>();
  for (const result of results) resultPackages.add(packageOfResult(result,),);
  for (const packageDirectory of resultPackages) {
    /**
     Outcomes of this package's checks in this run.
     */
    const packageOutcomes = outcomes.filter(function isOfPackage(entry,) {
      /**
       The entry's result.
       */
      const { result: entryResult, } = entry;
      return packageOfResult(entryResult,) === packageDirectory;
    },)
      .map(function kindOf(entry,) {
        /**
         The entry's outcome.
         */
        const { outcome: entryOutcome, } = entry;
        return entryOutcome.kind;
      },);
    if (packageOutcomes.every(function isPass(kind,) {
      return kind === 'passed';
    },)) {
      passedPackages.add(packageDirectory,);
    }
  }
  /**
   The comparisons, one per result, in the order results were given.
   */
  const comparisons = outcomes.map(function comparisonOf({
    result: entryResult,
    outcome: entryOutcome,
  },): CheckComparison {
    /**
     The package the check belongs to.
     */
    const packageDirectory = packageOfResult(entryResult,);
    if (entryOutcome.kind === 'unknown') {
      return verdictOf({
        after: entryResult,
        verdict: 'unknown',
        reason: entryOutcome.cause,
      },);
    }
    if (entryOutcome.kind === 'red') {
      if (earlierFailed.has(packageDirectory,)) {
        return verdictOf({
          after: entryResult,
          verdict: 'already-red',
          reason: `package ${packageDirectory} is on the list of failed packages from an earlier run and its check still fails`,
        },);
      }
      return verdictOf({
        after: entryResult,
        verdict: 'newly-red',
        reason: `package ${packageDirectory} is not on the list of failed packages from an earlier run and its check fails after the update`,
      },);
    }
    if ((earlierFailed.has(packageDirectory,)) && (!redPackages.has(packageDirectory,))) {
      return verdictOf({
        after: entryResult,
        verdict: 'recovered',
        reason: `package ${packageDirectory} was on the list of failed packages and its checks pass now`,
      },);
    }
    return verdictOf({
      after: entryResult,
      verdict: 'still-green',
      reason: 'passes after the update',
    },);
  },);
  /**
   The failed package list for the next run: every package with a red check, plus a package on the list whose checks
   could not be judged now, and no package whose checks all passed.
   */
  const nextFailed = new Set<string>();
  for (const packageDirectory of resultPackages) {
    if (redPackages.has(packageDirectory,)) {
      nextFailed.add(packageDirectory,);
      continue;
    }
    if (passedPackages.has(packageDirectory,)) continue;
    if (
      (unknownPackages.has(packageDirectory,))
        && (earlierFailed.has(packageDirectory,))
    ) {
      nextFailed.add(packageDirectory,);
    }
  }
  /**
   The next failed package list, ordered.
   */
  const nextFailedList = [...nextFailed,].toSorted(function byName(
    left,
    right,
  ) {
    return left.localeCompare(right,);
  },);
  return {
    comparisons,
    failedPackages: nextFailedList,
  };
}
