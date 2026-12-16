/**
 Compares the unit test suites of fuzz packages whose original moved in the update, so a red suite becomes the same
 fix-forward report a red type check becomes.

 The suites run only when the update committed `pnpm-lock.yaml` and one of the originals a package declares moved in
 that lock. A lock move that touches none of them runs no suite and asks nothing more.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import { MOVED_ORIGINAL_TEST_PASS_DEADLINE_MS, } from './daily-update-check-bounds.ts';
import {
  resultIsRed,
  verdictOf,
} from './daily-update-check-comparison.ts';
import {
  repositoryFileText,
} from './daily-update-check-before-update.ts';
import {
  forkTestPackages,
  movedForkTests,
  runMovedForkTests,
} from './daily-update-fork-test-packages.ts';
import { PNPM_LOCK_FILE, } from './daily-update-lock-moves.ts';
import type {
  BeforeUpdate,
  CheckComparison,
  CheckEffects,
  CheckResult,
  PackageCheck,
} from './daily-update-package-check-types.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 Comparison for a unit test suite that ran only after the update because its original moved.

 @param run - the suite and its result

 @returns the comparison, red when the suite failed or was stopped after printing an error, unknown when it could not say

 @example
 ```ts
 const comparison = forkTestComparison(run,);
 ```
 */
export function forkTestComparison(run: {
  readonly check: PackageCheck;
  readonly result: CheckResult;
},): CheckComparison {
  /**
   The suite and its result.
   */
  const {
    check,
    result,
  } = run;
  /**
   Originals whose move triggered the suite, written for the reason.
   */
  const originals = (check.originalPackages ?? []).join(', ',);
  if (resultIsRed(result,)) {
    return verdictOf({
      after: result,
      verdict: 'newly-red',
      reason: `its original ${originals} moved in the update and the unit suite fails after it`,
    },);
  }
  if (result.status === 'passed') {
    return verdictOf({
      after: result,
      verdict: 'still-green',
      reason: `passes after the update; it ran because its original ${originals} moved`,
    },);
  }
  return verdictOf({
    after: result,
    verdict: 'unknown',
    reason: result.status === 'timed-out'
      ? 'timed out before printing an error, so it is unknown whether it passes'
      : 'did not run, so it is unknown whether it passes',
  },);
}

/**
 Compares the unit test suites of the fuzz packages whose original moved in this update.

 Runs no suite and reads no declaration when the update committed no pnpm lock or moved none of the originals the
 packages declare.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param before - what was taken before the update, with the packages that declare a unit test suite and the lock before

 @param reports - what the update groups did

 @param problems - where problems for the owner are collected

 @returns one comparison per suite that ran, in package order; none when the step failed, logged for the owner

 @example
 ```ts
 const comparisons = await forkTestComparisons({ effects, checkEffects, before, reports, problems: [], },);
 ```
 */
export async function forkTestComparisons({
  effects,
  checkEffects,
  before,
  reports,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly before: BeforeUpdate;
  readonly reports: readonly GroupReport[];
  readonly problems: string[];
}): Promise<readonly CheckComparison[]> {
  try {
    return await runForkTests({
      effects,
      checkEffects,
      before,
      reports,
    },);
  }
  catch (error) {
    // A failure here never fails the update or discards the checks already compared: it is told to the owner and the update goes on without it.
    effects.log(`testing the fuzz packages whose original moved failed: ${String(error,)}`,);
    problems.push(`Testing the fuzz packages whose original moved failed, and the update went on without it: ${String(error,)}`,);
    return [];
  }
}

/**
 Runs and compares the unit test suites of the fuzz packages whose original moved in this update.

 @param effects - the outside world of the update

 @param checkEffects - the outside world of the checks

 @param before - what was taken before the update

 @param reports - what the update groups did

 @returns one comparison per suite that ran, in package order

 @example
 ```ts
 const comparisons = await runForkTests({ effects, checkEffects, before, reports, },);
 ```
 */
async function runForkTests({
  effects,
  checkEffects,
  before,
  reports,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly before: BeforeUpdate;
  readonly reports: readonly GroupReport[];
}): Promise<readonly CheckComparison[]> {
  /**
   Whether this update committed a pnpm lock, which is the only lock whose move can move a fork's original.
   */
  const pnpmLockCommitted = reports.some(function committedLock(report,) {
    /**
     Paths this group committed.
     */
    const { committed, } = report;
    return committed.includes(PNPM_LOCK_FILE,);
  },);
  if (!pnpmLockCommitted)
    return [];
  /**
   The pnpm lock after the update.
   */
  const lockAfter = await repositoryFileText({
    effects,
    path: PNPM_LOCK_FILE,
  },);
  /**
   Packages that declare a workspace fork and its original.
   */
  const packages = await forkTestPackages({
    directories: before.unitTestPackages,
    checkEffects,
  },);
  /**
   The suites whose original moved.
   */
  const checks = movedForkTests({
    packages,
    lockBefore: before.pnpmLockBefore,
    lockAfter,
  },);
  if (checks.length > 0) {
    effects.log(
      `running ${checks.length} fuzz package unit suite(s) because an original moved: ${
        checks.map(function named(check,) {
          return `${check.package} ${(check.originalPackages ?? []).join(', ',)}`;
        },)
          .join('; ',)
      }`,
    );
  }
  /**
   Runs of the suites that ran.
   */
  const runs = await runMovedForkTests({
    checkEffects,
    checks,
    deadlineAt: checkEffects.now() + MOVED_ORIGINAL_TEST_PASS_DEADLINE_MS,
    log: effects.log,
  },);
  return runs.map(forkTestComparison,);
}
