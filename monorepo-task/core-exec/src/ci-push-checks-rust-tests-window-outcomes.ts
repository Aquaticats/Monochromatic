/**
 What a window test of the Rust tests check answers, why one is red, and each crate's outcome with its window test in it.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';
import { CRATE_WINDOW_TEST_TARGET_NAME, } from './ci-push-checks-rust-tests-other-checks.ts';
import { crateRedReasonOf, } from './ci-push-checks-rust-tests-task.ts';

//region What a window test run answers

/**
 What became of one crate's window test.
 */
export type CrateWindowOutcome = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   The task that ran, which runs it again.
   */
  readonly task: string;
  /**
   Whether the window test passed, failed, or was not started.
   */
  readonly verdict: PackageTestOutcome['verdict'];
  /**
   Why it is red, or an empty string for a pass.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   How long it took, in milliseconds.
   */
  readonly milliseconds: number;
};

//endregion What a window test run answers

//region Judging and merging

/**
 Why one window test run is red, in words that name it, or an empty string when it passed. A run is green only when a
 test ran, as for the crate's other tests.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 windowRedReasonOf({ run: { status: 0, output: '' } });
 ```
 */
export function windowRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  /**
   Why the run is red in the words of a crate's tests.
   */
  const reason = crateRedReasonOf({ run, },);
  return reason.replaceAll(
    'test task',
    `${CRATE_WINDOW_TEST_TARGET_NAME} task`,
  );
}

/**
 Each crate's outcome with its window test in it: red when either is red, and the task that runs each red one again.

 @param outcomes - what became of each crate's tests

 @param windows - what became of each window test

 @returns each crate's outcome

 @example
 ```ts
 withWindowOutcomes({ outcomes: [], windows: [] });
 ```
 */
export function withWindowOutcomes({
  outcomes,
  windows,
}: {
  readonly outcomes: readonly PackageTestOutcome[];
  readonly windows: readonly CrateWindowOutcome[];
},): readonly PackageTestOutcome[] {
  /**
   Each window test by its crate.
   */
  const windowOf = new Map(windows.map(function byFolder(window: CrateWindowOutcome,): readonly [
    string,
    CrateWindowOutcome,
  ] {
    return [
      window.folder,
      window,
    ];
  },),);
  return outcomes.map(function withWindow(outcome: PackageTestOutcome,): PackageTestOutcome {
    /**
     The crate's window test, when it has one.
     */
    const window = windowOf.get(outcome.folder,);
    if (window === undefined) return outcome;
    /**
     The two times together.
     */
    const milliseconds = outcome.milliseconds + window.milliseconds;
    if (window.verdict === 'passed') return {
      ...outcome,
      milliseconds,
    };
    /**
     Both reasons, the crate's tests' first.
     */
    const reason = [
      outcome.reason,
      window.reason,
    ]
      .filter(function isSaid(words: string,): boolean {
        return words !== '';
      },)
      .join('; ',);
    return {
      folder: outcome.folder,
      verdict: (outcome.verdict === 'passed') && (window.verdict === 'not-looked-at') ? 'not-looked-at' : 'failed',
      reason,
      failingLines: [
        ...outcome.failingLines,
        ...window.failingLines,
      ],
      redTasks: [
        ...outcome.redTasks,
        window.task,
      ],
      milliseconds,
    };
  },);
}

//endregion Judging and merging
