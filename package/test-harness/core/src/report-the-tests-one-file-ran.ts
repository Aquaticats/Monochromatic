/**
 Counts the tests one file ran, and ends a passing file with the line that says how many.

 A suite with an empty name prints nothing when it passes, so without this line a file whose suites ran no test looked
 like one that passed. The line and the two refusals are written when the process ends:

 - `[PASS] <file>: <n> tests` for a file that passes;
 - a failure, and status 1, for a file none of whose tests ran or was skipped;
 - a failure, and status 1, for a process that ends while a test or suite is still running.

 A file that already fails says why where it fails, and ends with no line.

 Only the main thread of the process that runs the file speaks. A worker thread and a process the file starts count
 what nobody reads.

 What this cannot see is a file that never awaits a describe or an it: this module loads with the first one that runs.
 `refuse-a-test-file-that-ran-no-test.ts`, preloaded by a program that starts test files, refuses that file.

 @module
 */

import { writeSync, } from 'node:fs';
import { basename, } from 'node:path';
import process from 'node:process';
import { isMainThread, } from 'node:worker_threads';
import type {
  ExecutionKind,
  ExecutionOptions,
} from './execution-types.ts';
import {
  isTheProcessOfTheTestFile,
  markTheProcessOfATestFile,
} from './mark-the-process-of-a-test-file.ts';

//region What a file is counted as -- held in the runtime every copy of the harness shares

/**
 A test or suite that has started and has not ended.
 */
export type RunningDescriptor = {
  /**
   Whether it is a test or a suite.
   */
  readonly kind: ExecutionKind;
  /**
   Name its author gave it, empty for a suite without one.
   */
  readonly name: string;
};

/**
 What one file's descriptors have done so far.

 A descriptor a test body runs is what that test is about, so it is never counted here. A test counts once however
 often it repeats, alone or with its suite.
 */
export type FileTally = {
  /**
   Tests that ran and did what they were expected to.
   */
  passed: number;
  /**
   Tests that failed. A file that ends with status 0 anyway caught the failure itself.
   */
  failed: number;
  /**
   Tests left out with `skip`.
   */
  skippedTests: number;
  /**
   Suites left out with `skip`, whose tests are never looked at and so cannot be counted.
   */
  skippedSuites: number;
  /**
   Tests and suites that have started and not ended.
   */
  readonly running: Set<RunningDescriptor>;
};

//endregion What a file is counted as

//region The end of the file

/**
 One count with its noun.

 @param count - how many

 @param noun - what is counted, in the singular

 @returns both, with the plural where the count asks for it

 @example
 ```ts
 counted({ count: 1, noun: 'test', }); // '1 test'
 ```
 */
function counted({
  count,
  noun,
}: {
  readonly count: number;
  readonly noun: string;
},): string {
  return `${String(count,)} ${noun}${count === 1 ? '' : 's'}`;
}

/**
 The line a passing file ends with.

 @param file - name of the test file

 @param tally - what the file's descriptors did

 @returns the line, without its line break

 @example
 ```ts
 passLineOf({ file: 'a.unit.test.ts', tally, }); // '[PASS] a.unit.test.ts: 2 tests, 1 skipped'
 ```
 */
function passLineOf({
  file,
  tally,
}: {
  readonly file: string;
  readonly tally: FileTally;
},): string {
  /**
   Counts in the order a reader needs them, each left out when it is nothing, except the tests that passed.
   */
  const parts = [
    counted({
      count: tally.passed,
      noun: 'test',
    },),
    ...tally.failed > 0
      ? [`${counted({
        count: tally.failed,
        noun: 'failure',
      },)} the file caught`,]
      : [],
    ...tally.skippedTests > 0 ? [`${String(tally.skippedTests,)} skipped`,] : [],
    ...tally.skippedSuites > 0
      ? [`${counted({
        count: tally.skippedSuites,
        noun: 'suite',
      },)} skipped`,]
      : [],
  ];
  return `[PASS] ${file}: ${parts.join(', ',)}`;
}

/**
 Fails the file, naming it and why. The status is set first, so a closed standard error cannot leave the file passing.

 @param file - name of the test file

 @param reason - what is wrong and how to put it right

 @example
 ```ts
 failTheFile({ file: 'a.unit.test.ts', reason: 'no test ran in this file', });
 ```
 */
function failTheFile({
  file,
  reason,
}: {
  readonly file: string;
  readonly reason: string;
},): void {
  process.exitCode = 1;
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- Node exit cannot drain async writes; corked-stderr regression and no option in rule schema documented in doc/troubleshooting/module-test-unhandled-rejection.md.
  writeSync(
    2,
    `[error] [${file}] [FAIL] ${reason}\n`,
  );
}

/**
 Says what the file did, as the process ends.

 @param code - status the process is ending with

 @param file - name of the test file

 @param tally - what the file's descriptors did

 @example
 ```ts
 process.on('exit', (code,) => endTheFile({ code, file: 'a.unit.test.ts', tally, }),);
 ```
 */
function endTheFile({
  code,
  file,
  tally,
}: {
  readonly code: number;
  readonly file: string;
  readonly tally: FileTally;
},): void {
  // A file that fails has said why where it failed, and gets no line.
  if ((code !== 0) || (Number(process.exitCode ?? 0,) !== 0))
    return;
  /**
   How many tests and suites have started and not ended.
   */
  const { size: stillRunning, } = tally.running;
  if (stillRunning > 0) {
    /**
     Names of what was cut off, outer before inner as they started, each quoted so that a line break in a name stays in
     the line.
     */
    const names = [...tally.running,]
      .filter(function isNamed(descriptor: RunningDescriptor,): boolean {
        return descriptor.name !== '';
      },)
      .map(function quoted(descriptor: RunningDescriptor,): string {
        return `${descriptor.kind} ${JSON.stringify(descriptor.name,)}`;
      },);
    failTheFile({
      file,
      reason: `the process ended while these were still running: ${names.join(', ',)}. `
        + 'A process.exit inside a test, or a promise that never settles while nothing else keeps the process alive, '
        + 'ends the file before its tests finish.',
    },);
    return;
  }
  /**
   Everything the file ran or left out.
   */
  const accounted = [
    tally.passed,
    tally.failed,
    tally.skippedTests,
    tally.skippedSuites,
  ];
  if (accounted.every(function isNothing(count: number,): boolean {
    return count === 0;
  },)) {
    failTheFile({
      file,
      reason: 'no test ran in this file: none of its suites holds an it. Give a suite an it, or mark what cannot run '
        + 'here with skip, which the file\'s line then counts.',
    },);
    return;
  }
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- Node exit cannot drain async writes; corked-stderr regression and no option in rule schema documented in doc/troubleshooting/module-test-unhandled-rejection.md.
  writeSync(
    2,
    `${
      passLineOf({
        file,
        tally,
      },)
    }\n`,
  );
}

//endregion The end of the file

//region Counting

/**
 Starts the count of this process's file, and has the file's own process say it at the end.

 @returns the empty count

 @example
 ```ts
 runtime.tally ??= startFileTally();
 ```
 */
export function startFileTally(): FileTally {
  /**
   Count of a file none of whose descriptors has ended yet.
   */
  const tally: FileTally = {
    passed: 0,
    failed: 0,
    skippedTests: 0,
    skippedSuites: 0,
    running: new Set<RunningDescriptor>(),
  };
  // A caller that imported `describe.ts` itself loaded no entry that marked the process.
  markTheProcessOfATestFile();
  if ((!isMainThread) || (!isTheProcessOfTheTestFile()))
    return tally;
  /**
   File the process was started on, read now because a test may replace the arguments.
   */
  const [, script,] = process.argv;
  /**
   Name the line and the refusals carry.
   */
  const file = script === undefined ? 'this program' : basename(script,);
  process.on(
    'exit',
    function endTheFileAtExit(code: number,): void {
      endTheFile({
        code,
        file,
        tally,
      },);
    },
  );
  return tally;
}

/**
 Runs one descriptor of the file, adding what it did to the file's count.

 @param tally - the file's count

 @param options - runner callback and what kind of descriptor it is

 @returns what the descriptor's run returned

 @throws what the run threw, after counting a test's failure

 @example
 ```ts
 await runTallied({ tally, options, });
 ```
 */
export async function runTallied<Result,>({
  tally,
  options,
}: {
  readonly tally: FileTally;
  readonly options: ExecutionOptions<Result>;
},): Promise<Result> {
  /**
   Whether this run adds to what was counted: a repeated suite runs its tests again, and they are the same tests.
   */
  const isFirstRun = options.isRepeat !== true;
  if (options.isSkipped === true) {
    if (isFirstRun) {
      if (options.kind === 'test')
        tally.skippedTests += 1;
      else
        tally.skippedSuites += 1;
    }
    return await options.run();
  }
  /**
   This run, held until it ends, so a process that ends first can name it.
   */
  const running: RunningDescriptor = {
    kind: options.kind,
    name: options.name,
  };
  tally.running
    .add(running,);
  /**
   Ends the run's place among the running ones however it ends.
   */
  using ended = {
    [Symbol.dispose](): void {
      tally.running
        .delete(running,);
    },
  };
  try {
    /**
     What the descriptor answered.
     */
    const result = await options.run();
    if (isFirstRun && (options.kind === 'test'))
      tally.passed += 1;
    return result;
  }
  catch (error) {
    if (options.kind === 'test')
      tally.failed += 1;
    throw error;
  }
}

//endregion Counting
