/**
 One package's unit test task: running it through Pants, and judging what it left.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 The line Pants prints when a goal found nothing to run, and it then ends with status 0: a run that printed it ran no
 test.
 */
export const PANTS_RAN_NOTHING = 'No codegen files/targets matched';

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
export type PackageTestRun = {
  /**
   The exit status.
   */
  readonly status: number;
  /**
   Standard output and standard error, in the order they arrived.
   */
  readonly output: string;
};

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
  return await runTestTask({
    task: packageUnitTestTaskOf({ folder, },),
    cwd,
  },);
}

/**
 Runs one task through Pants, printing what it prints as it arrives and keeping it for the verdict.

 @param task - the task reference

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runTestTask({ task: '//package/or-throw/core:test:unit', cwd: process.cwd() });
 ```
 */
export async function runTestTask({
  task,
  cwd,
}: {
  readonly task: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  /**
   The Pants process.
   */
  const child = spawn(
    PANTS_PROGRAM,
    [...pantsExportCodegenArgsOf({ task, },),],
    {
      cwd,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Everything it prints, as it arrives.
   */
  const pieces: string[] = [];
  for (const stream of [
    child.stdout,
    child.stderr,
  ]) {
    stream.setEncoding('utf8',)
      .on(
      'data',
      function collectAndPrint(chunk: string,): void {
        pieces.push(chunk,);
        process.stdout
          .write(chunk,);
      },
      );
  }
  /**
   How the child ended.
   */
  const ended: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   The exit status, which a signal replaces with 1.
   */
  const [code,] = ended;
  return {
    status: (typeof code) === 'number' ? code : 1,
    output: pieces.join('',),
  };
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

 @param tiers - the words that mark such a line, the surest first

 @returns at most {@link FAILING_LINE_LIMIT} lines, each cut to {@link FAILING_LINE_LENGTH} characters

 @example
 ```ts
 failingLinesOf({ output: 'ok\n AssertionError: expected 1\n' }); // [' AssertionError: expected 1']
 ```
 */
export function failingLinesOf({
  output,
  tiers = FAILING_LINE_MARK_TIERS,
}: {
  readonly output: string;
  readonly tiers?: readonly (readonly string[])[];
},): readonly string[] {
  /**
   The output's lines.
   */
  const lines = output.split('\n',);
  /**
   The lines found so far, each once.
   */
  const found = new Set<string>();
  for (const marks of tiers) {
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
