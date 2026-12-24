/**
 One package's unit test task: running it through Pants, and judging what it left.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import {
  PANTS_RAN_NOTHING,
  runCapturedPantsTask,
  type CapturedPantsRun,
} from './pants-task-run.ts';

//region Constants

/**
 How many of a red package's failing lines the run's last lines repeat.
 */
const FAILING_LINE_LIMIT = 5;

/**
 How many characters of one failing line the run's last lines repeat.
 */
const FAILING_LINE_LENGTH = 300;

/**
 The words that mark a line of a test run as saying what failed, the surest first. A test that exercises an error path
 prints the harness's `[error]` lines while passing, so those are read only when nothing surer is there.
 */
const FAILING_LINE_MARK_TIERS: readonly (readonly string[])[] = [
  [
    'unit test file failed:',
    'test files failed',
  ],
  [
    'AssertionError',
    'error TS',
  ],
  [
    'Error:',
    '[ERROR]',
    '✖',
  ],
  [
    '[FAIL]',
    '[error]',
  ],
];

//endregion Constants

//region What a test run answers

/**
 What one package's test task left: its exit status and everything it printed.
 */
export type PackageTestRun = CapturedPantsRun;

/**
 Runs one package's unit test task.
 */
export type PackageTestRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<PackageTestRun>;

//endregion What a test run answers

//region Running a test task

/**
 Runs one package's unit test task through Pants, printing what it prints as it arrives and keeping it for the verdict.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runPackageTest({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function runPackageTest({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runCapturedPantsTask({
    task: packageUnitTestTaskOf({ folder, },),
    cwd,
  },);
}

//endregion Running a test task

//region Judging a run

/**
 Why one test run is red, or an empty string when it passed: it ended with a status of its own, or Pants ran no target.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 redReasonOf({ run: { status: 1, output: '' } }); // 'its test task ended with exit status 1'
 ```
 */
export function redReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  if (run.status !== 0) return `its test task ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its test task ran no target';
  return '';
}

/**
 The lines of one run's output that say what failed, the surest first.

 @param output - everything the run printed

 @returns at most {@link FAILING_LINE_LIMIT} lines, each cut to {@link FAILING_LINE_LENGTH} characters

 @example
 ```ts
 failingLinesOf({ output: 'ok\n AssertionError: expected 1\n' }); // [' AssertionError: expected 1']
 ```
 */
export function failingLinesOf({ output, }: { readonly output: string; },): readonly string[] {
  /**
   The output's lines.
   */
  const lines = output.split('\n',);
  /**
   The lines found so far, each once.
   */
  const found = new Set<string>();
  for (const marks of FAILING_LINE_MARK_TIERS) {
    for (const line of lines) {
      if (found.size >= FAILING_LINE_LIMIT) return [...found,];
      if (marks.some(function isMarked(mark: string,): boolean {
        return line.includes(mark,);
      },)) found.add(line.slice(
        0,
        FAILING_LINE_LENGTH,
      ),);
    }
  }
  return [...found,];
}

//endregion Judging a run
