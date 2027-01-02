/**
 One package's unit test and type check tasks: running them through Pants, and judging what they left.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { AsyncLocalStorage, } from 'node:async_hooks';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import type { NeededStep, } from './ci-push-checks-package-tests-runner-needs.ts';
import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import { HELD_OUTPUT_MILLISECONDS, } from './end-a-process-and-everything-below-it.ts';
import { limitOfProgram, } from './limit-of-a-started-program.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { boundedLinesWriter, } from './pass-on-output-with-long-lines-cut.ts';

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
 The line Pants prints when it retries a workspace adhoc process because the filesystem changed while it ran. The
 wording is Pants' own (`graph/src/lib.rs` of the Pants 2.34.0 that `pants.toml` pins): a type check whose workspace
 step Pants retried this way and completed without a compiler line still ran the compiler, on the accepted attempt
 against the build information the first attempt wrote, so the silent run passes.
 */
const PANTS_RETRIED_WORKSPACE_MARK = 'Filesystem changed during run: retrying `@rule(pants.core.util_rules.adhoc_process_support.run_prepared_adhoc_process(environment:workspace))`';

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
 The longest one part may run before it is stopped, so a test that never ends costs its own part and not the rest of the
 leg. A part is one task of a package or one part of a package's unit test files, whose files' times add up to about 16
 minutes, four on the clock (`PACKAGE_PART_TARGET_MILLISECONDS`). The slowest unit test file measured on GitHub's four-processor runners took 324 s,
 and on a rented four-processor machine 376 s (`run-one-test-file-under-a-limit.ts` documents both). A part stopped at
 1,200 s ends well before the job's 75-minute limit and the leg's 30-minute start limit, and leaves a hung file inside a
 part to the file limit the discovery program applies.
 */
export const PART_LIMIT_MILLISECONDS = 1_200_000;

/**
 How many characters of one line are printed to the job log. The longest line of the legs that ran to their end in runs
 51682254846 and 51688631828 had 21,814 characters; a line of 1,000,087 characters, which `package-paused/electron-infra/core`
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
   The signal that ended it, when one did: a signal leaves no exit status of its own, so `status` then reads 1.
   */
  readonly signal?: string;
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
  readonly write?: (text: string,) => void;
}) => Promise<PackageTestRun>;

/**
 The buffer one package's output goes to while its run is active, absent when lines go to standard output.
 */
export const packageOutputWriters: AsyncLocalStorage<(text: string,) => void> = new AsyncLocalStorage<(text: string,) => void>();

//endregion What a test run answers

//region Running a test task

/**
 The exit status a shell gives a program it cannot start, which a missing one is given here.
 */
const NOT_STARTED_STATUS = 127;

/**
 The limit of a step that sets none of its own, because the one task it runs carries a limit.
 */
export const TASK_ENDS_ITSELF: unique symbol = Symbol('step without a limit because its one task carries it',);

/**
 Writes text to standard output as it is.

 @param text - the text

 @example
 ```ts
 toStandardOutput('a line\n');
 ```
 */
function toStandardOutput(text: string,): void {
  /**
   The buffer of the package this output belongs to.
   */
  const write = packageOutputWriters.getStore();
  if (write !== undefined) {
    write(text);
    return;
  }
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

 @param limitMilliseconds - how long it may run; `TASK_ENDS_ITSELF` means no limit of the step's own.
 Only a step that runs one task carrying its own limit may pass that:
 the publish workflow's `crate-publish-test-step.ts`,
 whose Pants task has the `timeout` and whose job keeps `timeout-minutes` as the outer bound.

 @param heldOutputMilliseconds - how long its output may stay open once it is gone

 @param environment - variables it is given beside this process's own

 @param write - where the output goes, defaulting to standard output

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
  write,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly limitMilliseconds?: number | typeof TASK_ENDS_ITSELF;
  readonly heldOutputMilliseconds?: number;
  readonly environment?: Readonly<Record<string, string>>;
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  /**
   Where the program's output goes: the given writer, or the step's standard output.
   */
  const writeOutput = write ?? toStandardOutput;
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
      write: writeOutput,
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
   What ends the program at its limit, cleared when the run is over. Absent where the task ends itself.
   */
  using limit = ((typeof limitMilliseconds) === 'symbol') ? undefined : limitOfProgram({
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
      writeOutput(why,);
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
     The exit status and the signal that ended it, of which a signal leaves the status at 1.
     */
    const [code, signal,] = ended;
    return {
      status: (typeof code) === 'number' ? code : 1,
      ...((typeof signal) === 'string' ? { signal, } : {}),
      output: pieces.join('',),
      ...((limit?.passed() === true) && ((typeof limitMilliseconds) === 'number') ? { stoppedAfterMilliseconds: limitMilliseconds, } : {}),
    };
  }
  catch (error) {
    /**
     Why the program did not run.
     */
    const why = `Error: ${file} could not be started: ${String(error,)}\n`;
    writeOutput(why,);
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
 await runNeededStep({ step: { kind: 'task', target: '//package/logger/core:build' }, cwd: process.cwd() });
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
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly environment?: Readonly<Record<string, string>>;
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: packageUnitTestTaskOf({ folder, },), },),
    cwd,
    environment,
    ...(write === undefined ? {} : { write, }),
  },);
}

//endregion Running a test task

//region Judging a run

/**
 The end of a run's output, for a red sentence to carry: its last lines that say anything, each cut, joined in one
 line.

 @param output - everything the run printed

 @returns the last lines, or an empty string when it printed nothing that says anything

 @example
 ```ts
 endOfOutputOf({ output: 'one\ntwo\n' }); // 'one | two'
 ```
 */
function endOfOutputOf({ output, }: { readonly output: string; },): string {
  return output
    .split('\n',)
    .filter(function saysAnything(line: string,): boolean {
      return line !== '';
    },)
    .slice(-FAILING_LINE_LIMIT,)
    .map(function cut(line: string,): string {
      return line.slice(
        0,
        FAILING_LINE_LENGTH,
      );
    },)
    .join(' | ',);
}

/**
 A red reason with the end of its run's output after it, when the run printed any.

 @param reason - why the run is red

 @param output - everything the run printed

 @returns the reason and the end of the output, or the reason alone

 @example
 ```ts
 withEndOfOutputOf({ reason: 'its type check ended with exit status 2', output: '' }); // 'its type check ended with exit status 2'
 ```
 */
function withEndOfOutputOf({
  reason,
  output,
}: {
  readonly reason: string;
  readonly output: string;
},): string {
  /**
   The end of the run's output.
   */
  const end = endOfOutputOf({ output, },);
  return end === '' ? reason : `${reason}; the end of its output: ${end}`;
}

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
  if (run.signal !== undefined) return `its test task ended with signal ${run.signal}`;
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
  if (run.signal !== undefined) return `its part ended with signal ${run.signal}`;
  if (run.status !== 0) return `its part ended with exit status ${String(run.status,)}`;
  return '';
}

/**
 Why one type check run is red, or an empty string when it passed: a signal or a status of its own ended it, Pants
 ran no target, or a compiler that prints what it wrote printed nothing of having run and no step of it was retried
 after a filesystem change during the run. A red sentence that names how it ended carries the end of its output.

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
  if (run.signal !== undefined) {
    return withEndOfOutputOf({
      reason: `its type check ended with signal ${run.signal}`,
      output: run.output,
    },);
  }
  if (run.status !== 0) {
    return withEndOfOutputOf({
      reason: `its type check ended with exit status ${String(run.status,)}`,
      output: run.output,
    },);
  }
  if (run.output
    .includes(PANTS_RAN_NOTHING,)) return 'its type check ran no target';
  if (prints && (!run.output
    .includes(COMPILER_WROTE_MARK,))) {
    // Pants retried the workspace step after a filesystem change during the run and the accepted attempt printed
    // nothing: the compiler ran against the build information its first attempt wrote (Pants' retry in
    // `graph/src/lib.rs` of 2.34.0 discards the invalidated attempt, whose output was never logged).
    if (run.output
      .includes(PANTS_RETRIED_WORKSPACE_MARK,)) return '';
    return withEndOfOutputOf({
      reason: 'its type check printed no line of the TypeScript compiler',
      output: run.output,
    },);
  }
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
