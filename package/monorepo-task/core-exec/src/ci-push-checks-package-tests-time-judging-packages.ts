/**
 Reads which packages have a unit test that judges time, so each runs alone.

 The helpers are the time judges of `package/test-harness/core-expect`, named in one list beside the rule:
 A test that uses one compares a program with one that does nothing, and neighbours slow the program down more than the
 control, so a package with such a unit test must have the machine to itself.
 GitHub run 52913130860 failed `package/claude-code-plugin/statusline` at 3.82 times the control, at most 3.5 allowed.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { runProgram, } from './github-actions-step-support-program.ts';

//region Constants

/**
 The time-judging helpers of `package/test-harness/core-expect`.
 */
export const TIME_JUDGING_TEST_HELPERS: readonly string[] = [
  'assertGrowthOverSeries',
  'assertGrowthOverSeriesAsync',
  'expectLinearTimeGrowth',
  'expectLinearTimeGrowthAsync',
  'expectWithinTimesOfControl',
];

/**
 The answer of a failed read of the time-judging test packages, which makes every package run alone.
 */
export const TIME_JUDGING_READ_FAILED: unique symbol = Symbol('time-judging test packages read failed',);

//endregion Constants

//region Reading the time-judging test packages

/**
 The package folders, or the failed-read sentinel.
 */
export type TimeJudgingTestPackagesRead = readonly string[] | typeof TIME_JUDGING_READ_FAILED;

/**
 Reads the packages whose unit test files use a time-judging helper, with one `git grep` over the checkout's test files.

 @param cwd - the checkout root

 @returns the package folders, or {@link TIME_JUDGING_READ_FAILED} when Git cannot answer

 @example
 ```ts
 await readTimeJudgingTestPackagesOf(process.cwd());
 ```
 */
export async function readTimeJudgingTestPackagesOf(cwd: string,): Promise<TimeJudgingTestPackagesRead> {
  /**
   What Git Grep answered.
   */
  const found = await runProgram({
    file: 'git',
    args: [
      'grep',
      '--files-with-matches',
      '--extended-regexp',
      '-e',
      TIME_JUDGING_TEST_HELPERS.join('|',),
      '--',
      ':(glob)package/*/*/src/**/*.unit.test.ts',
    ],
    cwd,
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (found.status === 1) return [];
  if (found.status !== 0) return TIME_JUDGING_READ_FAILED;
  return [...new Set(found.stdout
    .split('\n',)
    .filter(function isPath(path: string,): boolean {
      return path !== '';
    },)
    .map(function packageOf(path: string,): string {
      /**
       The package, its category and its name.
       */
      const [packageFolder, category, name,] = path.split('/',);
      return `${packageFolder}/${category}/${name}`;
    },),),];
}

//endregion Reading the time-judging test packages
