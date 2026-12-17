/**
 Tells a check that the update broke from one that was already broken.

 A check stopped at its time bound after printing an error counts as a failure: the error line is what it saw, and a
 stop that printed nothing about the package stays unknown.

 @module
 */

import type {
  CheckComparison,
  CheckResult,
  CheckVerdict,
} from './daily-update-package-check-types.ts';

/**
 How a check stood on one side of the update: how it ended, with a stop that printed an error read as a failure.
 */
type CheckStanding = 'build-failed' | 'failed' | 'not-run' | 'passed' | 'stopped-with-error' | 'timed-out';

/**
 What a result says about the package.

 @param result - a result

 @returns its standing

 @example
 ```ts
 standingOf({ check, status: 'timed-out', seconds: 600.5, firstError, },); // 'stopped-with-error'
 ```
 */
function standingOf(result: CheckResult,): CheckStanding {
  if (result.status !== 'timed-out')
    return result.status;
  return result.firstError === undefined ? 'timed-out' : 'stopped-with-error';
}

/**
 How each standing reads before the update, in the words a comparison's reason uses.
 */
const BEFORE_WORDS: Readonly<Record<CheckStanding, string>> = {
  'build-failed': 'could not be built',
  failed: 'failed',
  'not-run': 'did not run',
  passed: 'passed',
  'stopped-with-error': 'printed an error and was stopped at its time bound',
  'timed-out': 'timed out before printing an error',
};

/**
 How each standing reads after the update, in the words a comparison's reason uses.
 */
const AFTER_WORDS: Readonly<Record<CheckStanding, string>> = {
  'build-failed': 'cannot be built after it',
  failed: 'fails after it',
  'not-run': 'did not run',
  passed: 'passes after it',
  'stopped-with-error': 'was stopped at its time bound after printing an error',
  'timed-out': 'timed out before printing an error',
};

/**
 Whether a standing is a check that did not pass, which is what makes a package red.

 @param standing - how a check stood

 @returns true when it did not pass

 @example
 ```ts
 isRed('stopped-with-error',); // true
 ```
 */
function isRed(standing: CheckStanding,): boolean {
  if (standing === 'build-failed')
    return true;
  return (standing === 'failed') || (standing === 'stopped-with-error');
}

/**
 Whether a check's result is red: it failed, its build failed, or it was stopped at its bound after printing an error.
 A stop that printed no error says nothing about the package and is not red.

 @param result - a result

 @returns true when the result reports the package red

 @example
 ```ts
 resultIsRed({ check, status: 'failed', seconds: 1, },); // true
 ```
 */
export function resultIsRed(result: CheckResult,): boolean {
  return isRed(standingOf(result,),);
}

/**
 The sentence that says how a check stood on both sides of the update.

 @param earlier - how it stood before

 @param later - how it stood after

 @returns the words, which name a stop at the bound as what it is

 @example
 ```ts
 const reason = standingWords('passed', 'stopped-with-error',);
 ```
 */
function standingWords({
  earlier,
  later,
}: {
  readonly earlier: CheckStanding;
  readonly later: CheckStanding;
},): string {
  // Both sides stopped after printing an error: one sentence carries it without repeating the bound twice.
  if ((earlier === 'stopped-with-error') && (later === 'stopped-with-error'))
    return 'printed an error before the update and after it, and was stopped at its time bound both times';
  return `${BEFORE_WORDS[earlier]} before the update and ${AFTER_WORDS[later]}`;
}

/**
 Key a check is stored under: its package and task.

 @param result - a result

 @returns the key

 @example
 ```ts
 resultKey(result,); // 'package/a/b:lint:clippy'
 ```
 */
export function resultKey(result: CheckResult,): string {
  return `${result.check
    .package}:${result.check
      .task}`;
}

/**
 Builds the comparison of one check with a verdict and the reason for it.

 @param after - the check's result after the update

 @param before - the check's result before the update, absent when there was none

 @param verdict - what the comparison says

 @param reason - why

 @returns the comparison

 @example
 ```ts
 verdictOf({ after, verdict: 'still-green', reason: 'passes before and after the update', },);
 ```
 */
export function verdictOf({
  after,
  before,
  verdict,
  reason,
}: {
  readonly after: CheckResult;
  readonly before?: CheckResult;
  readonly verdict: CheckVerdict;
  readonly reason: string;
},): CheckComparison {
  return {
    check: after.check,
    verdict,
    reason,
    ...before === undefined ? {} : { before, },
    after,
  };
}

/**
 Compares one check's result after the update with its result before.

 @param after - the result after the update

 @param before - the result before the update, absent when the check did not exist then

 @returns the comparison

 @example
 ```ts
 compareOne({ after, before, },).verdict; // 'newly-red' when it passed before and fails now
 ```
 */
export function compareOne({
  after,
  before,
}: {
  readonly after: CheckResult;
  readonly before?: CheckResult;
},): CheckComparison {
  if (before === undefined) {
    return verdictOf({
      after,
      verdict: 'unknown',
      reason: 'the check did not exist before the update, so there is nothing to compare with',
    },);
  }
  /**
   How each side stood, with a stop that printed an error counted as a failure.
   */
  const earlier = standingOf(before,);
  /**
   How the check stood after the update.
   */
  const later = standingOf(after,);
  if ((earlier === 'timed-out') || (earlier === 'not-run')) {
    return verdictOf({
      after,
      before,
      verdict: 'unknown',
      reason: `before the update the check ${before.status}, so it is unknown whether it passed`,
    },);
  }
  if ((later === 'timed-out') || (later === 'not-run')) {
    return verdictOf({
      after,
      before,
      verdict: 'unknown',
      reason: `after the update the check ${after.status}, so it is unknown whether it passes`,
    },);
  }
  if (isRed(earlier,) && isRed(later,)) {
    return verdictOf({
      after,
      before,
      verdict: 'already-red',
      reason: standingWords({
        earlier,
        later,
      },),
    },);
  }
  if (isRed(earlier,)) {
    return verdictOf({
      after,
      before,
      verdict: 'recovered',
      reason: standingWords({
        earlier,
        later,
      },),
    },);
  }
  if (isRed(later,)) {
    return verdictOf({
      after,
      before,
      verdict: 'newly-red',
      reason: standingWords({
        earlier,
        later,
      },),
    },);
  }
  return verdictOf({
    after,
    before,
    verdict: 'still-green',
    reason: 'passes before and after the update',
  },);
}

/**
 Compares the pass before the update with the pass after it.
 A check is newly red only when it passed before and failed after;
 a check that failed before is already red and never reported again;
 a check stopped at its time bound after printing an error counts as a failure on that side;
 a check whose result on either side is not a clear pass or fail (stopped at its time bound without printing an error,
 not run, missing) is unknown.

 @param before - results before the update

 @param after - results after the update

 @returns one comparison per result after the update, in that order

 @example
 ```ts
 compareChecks({ before, after, },).filter(function isNew(entry,) { return entry.verdict === 'newly-red'; },);
 ```
 */
export function compareChecks({
  before,
  after,
}: {
  readonly before: readonly CheckResult[];
  readonly after: readonly CheckResult[];
},): readonly CheckComparison[] {
  /**
   Results before the update by key.
   */
  const earlier = new Map(before.map(function keyed(result,) {
    return [
      resultKey(result,),
      result,
    ] as const;
  },),);
  return after.map(function compareAfter(result,) {
    /**
     The same check before the update.
     */
    const prior = earlier.get(resultKey(result,),);
    return prior === undefined ? compareOne({ after: result, },) : compareOne({
      after: result,
      before: prior,
    },);
  },);
}
