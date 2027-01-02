/**
 Why a package's test, part and type check runs are red, and the lines of one run's output that say what failed.

 Imports only sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';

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

//region Judging a run

/**
 A red reason with the end of its run's output after it, when the run printed any: its last lines that say anything,
 each cut, joined in one line.

 @param reason - why the run is red

 @param output - everything the run printed

 @returns the reason and the end of the output, or the reason alone

 @example
 ```ts
 withEndOfOutputOf({ reason: 'its type check ended with exit status 2', output: 'one\ntwo\n' }); // 'its type check ended with exit status 2; the end of its output: one | two'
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
  const end = output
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
