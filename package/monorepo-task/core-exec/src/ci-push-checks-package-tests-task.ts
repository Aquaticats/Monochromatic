/**
 One package's unit test and type check tasks: running them through Pants, and judging what they left.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import type { NeededStep, } from './ci-push-checks-package-tests-runner-needs.ts';
import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import { HELD_OUTPUT_MILLISECONDS, } from './end-a-process-and-everything-below-it.ts';
import { limitOfProgram, } from './limit-of-a-started-program.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';
import { boundedLinesWriter, } from './pass-on-output-with-long-lines-cut.ts';
import { commandLineOfTask, } from './ci-push-checks-task-list-logic.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The line Pants prints when a goal found nothing to run, and it then ends with status 0: a run that printed it ran no
 test.
 */
export const PANTS_RAN_NOTHING = 'No codegen files/targets matched';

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

//region The bounds of one task

/**
 The Pants target that runs one part's unit test files from the checkout root.
 */
const UNIT_TEST_FILES_TASK = '//package/monorepo-task/core-exec:unit:files';

/**
 The longest one part may run before it is stopped, so a test that never ends costs its own part and not the rest of the
 leg. A part is one task of a package or one part of a package's unit test files, whose target is 8 minutes
 (`PACKAGE_PART_TARGET_MILLISECONDS`). The slowest unit test file measured on GitHub's four-processor runners took 324 s,
 and on a rented four-processor machine 376 s (`run-one-test-file-under-a-limit.ts` documents both). A part stopped at
 1,200 s ends well before the job's 75-minute limit and the leg's 30-minute start limit, and leaves a hung file inside a
 part to the file limit the discovery program applies.
 */
export const PART_LIMIT_MILLISECONDS = 1_200_000;

/**
 How many characters of one line are printed to the job log. The longest line of the legs that ran to their end in runs
 51682254846 and 51688631828 had 21,814 characters; a line of 1,000,087 characters, which `package/electron-infra/core`
 printed for a failed test, held its leg for minutes.
 */
const LOG_LINE_LIMIT = 32_000;

//endregion The bounds of one task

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
  /**
   After how long the run was stopped, or left out for a run that ended by itself.
   */
  readonly stoppedAfterMilliseconds?: number;
};

/**
 Runs one package's unit test task.
 */
export type PackageTestRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
}) => Promise<PackageTestRun>;

/**
 Runs one part of one package's unit test files.
 */
export type PackageTestFilesRunner = (request: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
}) => Promise<PackageTestRun>;

//endregion What a test run answers

//region Running a test task

/**
 The exit status a shell gives a program it cannot start, which a missing one is given here.
 */
const NOT_STARTED_STATUS = 127;

/**
 Writes text to standard output as it is.

 @param text - the text

 @example
 ```ts
 toStandardOutput('a line\n');
 ```
 */
function toStandardOutput(text: string,): void {
  process.stdout
    .write(text,);
}

/**
 Runs one program, printing what it prints as it arrives, keeping it for the verdict, and stopping it with everything it
 started when it outlasts its limit. Pants starts each task in a group of its own, so the end of Pants' group alone would
 leave the task running, and holding the output this waits for: a fuzz campaign ran two hours past its limit that way, and
 its job was cancelled (run 51808412880).

 @param file - the program

 @param args - its arguments

 @param cwd - the folder it runs in

 @param limitMilliseconds - how long it may run

 @param heldOutputMilliseconds - how long its output may stay open once it is gone

 @param environment - variables it is given beside this process's own

 @returns its status and output, with why in the output when it could not be started

 @example
 ```ts
 await runStreamed({ file: 'podman', args: ['--version'], cwd: process.cwd() });
 ```
 */
export async function runStreamed({
  file,
  args,
  cwd,
  limitMilliseconds = PART_LIMIT_MILLISECONDS,
  heldOutputMilliseconds = HELD_OUTPUT_MILLISECONDS,
  environment = {},
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly heldOutputMilliseconds?: number;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<PackageTestRun> {
  /**
   The process, leading a group of its own so that what it starts can be stopped with it.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd,
      env: {
        ...process.env,
        ...environment,
      },
      detached: true,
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
    /**
     Prints this stream's pieces with its long lines cut.
     */
    const print = boundedLinesWriter({
      limit: LOG_LINE_LIMIT,
      write: toStandardOutput,
    },);
    stream.setEncoding('utf8',)
      .on(
      'data',
      function collectAndPrint(chunk: string,): void {
        pieces.push(chunk,);
        print(chunk,);
      },
      );
  }
  /**
   What ends the program at its limit, cleared when the run is over.
   */
  using limit = limitOfProgram({
    child,
    limitMilliseconds,
    heldOutputMilliseconds,
    onHeldOutput: function sayWhy(): void {
      /**
       Why the output ends here.
       */
      const why = `${file} has ended, but a process it started still holds its output after ${
        String(heldOutputMilliseconds / MILLISECONDS_PER_SECOND,)
      } s; that process is left running\n`;
      pieces.push(why,);
      process.stdout
        .write(why,);
    },
  },);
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
      ...(limit.passed() ? { stoppedAfterMilliseconds: limitMilliseconds, } : {}),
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
 Meets one need of a package's tests: runs its Pants task, pulls its container image, or fetches its Git LFS files.

 The fetch installs Git LFS's filters in the checkout's own configuration first, without which `git lfs pull` leaves the
 pointer files in place, so it is for the throwaway checkout of a hosted runner.

 @param step - what to do

 @param cwd - the checkout root

 @param limitMilliseconds - how long it may run, where the usual limit of a task is too short

 @returns its status and output

 @example
 ```ts
 await runNeededStep({ step: { kind: 'task', target: '//package/forbidden-strings/cli:build' }, cwd: process.cwd() });
 ```
 */
export async function runNeededStep({
  step,
  cwd,
  limitMilliseconds,
}: {
  readonly step: NeededStep;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
},): Promise<PackageTestRun> {
  if (step.kind === 'image') return await runStreamed({
    file: 'podman',
    args: [
      'pull',
      step.target,
    ],
    cwd,
  },);
  if (step.kind === 'lfs') {
    /**
     The install of the filters in this checkout, whose failure is the step's.
     */
    const installed = await runStreamed({
      file: 'git',
      args: [
        'lfs',
        'install',
        '--local',
      ],
      cwd,
    },);
    if (installed.status !== 0) return installed;
    return await runStreamed({
      file: 'git',
      args: [
        'lfs',
        'pull',
        `--include=${step.target}`,
      ],
      cwd,
    },);
  }
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: step.target, },),
    cwd,
    ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
  },);
}

/**
 Runs one package's unit test task.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @param environment - variables the package's tests are given

 @returns the task's status and output

 @example
 ```ts
 await runPackageTest({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function runPackageTest({
  folder,
  cwd,
  environment = {},
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: packageUnitTestTaskOf({ folder, },), },),
    cwd,
    environment,
  },);
}

/**
 The command line that runs one part of a package's unit test files again at the checkout root.

 @param folder - repository-relative package folder

 @param files - the part's unit test files, relative to the package folder

 @returns the command line

 @example
 ```ts
 filePartCommandOf({ folder: 'package/a/core', files: ['src/a.unit.test.ts'] });
 ```
 */
export function filePartCommandOf({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: readonly string[];
},): string {
  return commandLineOfTask({
    words: [
      UNIT_TEST_FILES_TASK,
      '--',
      ...files.map(function pathOf(file: string,): string {
        return `${folder}/${file}`;
      },),
    ],
  },);
}

/**
 Runs one part of one package's unit test files through the discovery program, stopped at the part limit.

 @param folder - repository-relative package folder

 @param files - the part's unit test files, relative to the package folder

 @param cwd - the checkout root

 @param environment - variables the package's tests are given

 @returns the run's status and output

 @example
 ```ts
 await runPackageTestFiles({ folder: 'package/or-throw/core', files: ['src/wait.unit.test.ts'], cwd: process.cwd() });
 ```
 */
export async function runPackageTestFiles({
  folder,
  files,
  cwd,
  environment = {},
}: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<PackageTestRun> {
  /**
   The Pants invocation that runs the named files through the unit files target.
   */
  const invocation = pantsTaskInvocationOf({
    words: [
      UNIT_TEST_FILES_TASK,
      '--',
      ...files.map(function pathOf(file: string,): string {
        return `${folder}/${file}`;
      },),
    ],
  },);
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: invocation.args,
    cwd,
    environment: {
      ...environment,
      ...invocation.env,
    },
    limitMilliseconds: PART_LIMIT_MILLISECONDS,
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
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `its test task was stopped after running for ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} s`;
  }
  if (run.status !== 0) return `its test task ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its test task ran no target';
  return '';
}

/**
 Why one part of a package's unit test files is red, or an empty string when it passed.

 @param run - the part's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 partRedReasonOf({ run: { status: 1, output: '' } }); // 'its part ended with exit status 1'
 ```
 */
export function partRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `its part was stopped after running for ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} s`;
  }
  if (run.status !== 0) return `its part ended with exit status ${String(run.status,)}`;
  return '';
}

/**
 Why one type check run is red, or an empty string when it passed: it ended with a status of its own, Pants ran no
 target, or a compiler that prints what it wrote printed nothing of having run.

 @param run - the task's status and output

 @param prints - whether a passing run of the target prints a line of the compiler

 @returns the reason, or an empty string

 @example
 ```ts
 typeCheckRedReasonOf({ run: { status: 2, output: '' }, prints: true }); // 'its type check ended with exit status 2'
 ```
 */
export function typeCheckRedReasonOf({
  run,
  prints,
}: {
  readonly run: PackageTestRun;
  readonly prints: boolean;
},): string {
  if (run.stoppedAfterMilliseconds !== undefined) {
    return `its type check was stopped after running for ${String(run.stoppedAfterMilliseconds / MILLISECONDS_PER_SECOND,)} s`;
  }
  if (run.status !== 0) return `its type check ended with exit status ${String(run.status,)}`;
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its type check ran no target';
  if (prints && (!run.output
    .includes(COMPILER_WROTE_MARK,))) return 'its type check printed no line of the TypeScript compiler';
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
