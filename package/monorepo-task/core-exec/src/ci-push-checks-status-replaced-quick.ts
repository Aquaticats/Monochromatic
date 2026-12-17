/**
 The verdict of a run whose quick job GitHub replaced while it waited.

 A replacement quick job never ran a step, so it wrote no plan and no outputs; its run's later push covers every change
 the replaced quick job would have decided, because the next plan starts every check at its carried pass. The whole run
 therefore reads green, and the last job prints this sentence instead of one line per check.

 @module
 */

import type { RunReport, } from './ci-push-checks-status-logic.ts';

/**
 The sentence the last job prints for a run whose quick job was replaced while it waited.
 */
export const REPLACED_QUICK_RUN_MESSAGE = `The quick job was replaced by a later run of this workflow, whose annotation says so word for word; that later run covers every check of this commit, so this commit's status is green and nothing here failed.`;

/**
 The whole-run verdict for a run whose quick job GitHub replaced.

 @returns the green report with its one sentence

 @example
 ```ts
 replacedQuickRunReport();
 ```
 */
export function replacedQuickRunReport(): RunReport {
  return {
    checks: [],
    failedJobs: [],
    planned: 0,
    notNeeded: 0,
    moved: 0,
    passed: true,
    problem: '',
    replacedRun: REPLACED_QUICK_RUN_MESSAGE,
  };
}
