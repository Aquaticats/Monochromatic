/**
 One package's unit test and type check tasks: running them through Pants, and judging what they left.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import type { NeededStep, } from './ci-push-checks-package-tests-runner-needs.ts';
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
const PANTS_RAN_NOTHING = 'No codegen files/targets matched';

/**
 What starts the line the TypeScript compiler prints for each file it writes, which every type check does for its build
 information (`listEmittedFiles` of the shared compiler options). A run without it shows no sign that the compiler ran.
 */
const COMPILER_WROTE_MARK = 'TSFILE: ';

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
 The exit status a shell gives a program it cannot start, which a missing one is given here.
 */
const NOT_STARTED_STATUS = 127;

/**
 Runs one program, printing what it prints as it arrives and keeping it for the verdict.

 @param file - the program

 @param args - its arguments

 @param cwd - the folder it runs in

 @returns its status and output, with why in the output when it could not be started

 @example
 ```ts
 await runStreamed({ file: 'podman', args: ['--version'], cwd: process.cwd() });
 ```
 */
async function runStreamed({
  file,
  args,
  cwd,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<PackageTestRun> {
  /**
   The process.
   */
  const child = spawn(
    file,
    [...args,],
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
  try {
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
  catch (error) {
    /**
     Why the program did not run.
     */
    const why = `Error: ${file} could not be started: ${String(error,)}\n`;
    process.stdout
      .write(why,);
    return {
      status: NOT_STARTED_STATUS,
      output: `${pieces.join('',)}${why}`,
    };
  }
}

/**
 Meets one need of a package's tests: runs its Pants task, or pulls its container image.

 @param step - what to do

 @param cwd - the checkout root

 @returns its status and output

 @example
 ```ts
 await runNeededStep({ step: { kind: 'task', target: '//package/forbidden-strings/cli:build' }, cwd: process.cwd() });
 ```
 */
export async function runNeededStep({
  step,
  cwd,
}: {
  readonly step: NeededStep;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  if (step.kind === 'image') return await runStreamed({
    file: 'podman',
    args: [
      'pull',
      step.target,
    ],
    cwd,
  },);
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: step.target, },),
    cwd,
  },);
}

/**
 Runs one package's unit test task.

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
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: packageUnitTestTaskOf({ folder, },), },),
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
 Why one type check run is red, or an empty string when it passed: it ended with a status of its own, Pants ran no
 target, or the compiler printed nothing of having run.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 typeCheckRedReasonOf({ run: { status: 2, output: '' } }); // 'its type check ended with exit status 2'
 ```
 */
export function typeCheckRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  if (run.status !== 0) return `its type check ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its type check ran no target';
  if (!run.output
    .includes(COMPILER_WROTE_MARK,)) return 'its type check printed no line of the TypeScript compiler';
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
