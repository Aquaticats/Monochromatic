/**
 The fuzz check's task runner and its summary: the container-tests runner over the fuzz tasks' own needs, with the lines
 that name a fuzz failure.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  runContainerTasks,
  type ContainerTaskRunner,
} from './ci-push-checks-container-tests-run.ts';
import {
  containerSummaryLinesOf,
  type ContainerTaskOutcome,
} from './ci-push-checks-container-tests-summary.ts';
import { FUZZ_TASK_NEEDS, } from './ci-push-checks-fuzz.data.ts';
import {
  failingLinesOf,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { withoutColorCodes, } from './ci-push-checks-rust-tests-task.ts';
import type { ContainerTestNeed, } from './ci-push-checks-container-tests.data.ts';
import {
  DEFAULT_FUZZ_TASK_MILLISECONDS,
  FUZZ_TASK_MILLISECONDS,
} from './ci-push-checks-fuzz-task-times.data.ts';

//region Constants

/**
 The words that mark a line of a fuzz run as saying what failed, the surest first: the seed and the smallest failing
 input a property run prints, the artifact a libFuzzer run wrote, then the usual test failure lines.
 */
const FUZZ_FAILING_LINE_MARK_TIERS: readonly (readonly string[])[] = [
  [
    'Property failed',
    'Counterexample:',
    'Shrunk ',
    'Seed:',
    'seed:',
    'smallest failing input',
    'minimized',
    'Test unit written to',
    'artifact_prefix',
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
    'FAILED',
  ],
];

//endregion Constants

//region Reading a fuzz failure

/**
 The lines of one red fuzz run that say what failed, with the seed and smallest failing input first.

 @param output - everything the run printed

 @returns the lines

 @example
 ```ts
 fuzzFailingLinesOf({ output: 'Counterexample: x\nSeed: 7' }); // ['Counterexample: x', 'Seed: 7']
 ```
 */
export function fuzzFailingLinesOf({ output, }: { readonly output: string; },): readonly string[] {
  return failingLinesOf({
    output: output.split('\n',)
      .map(function stripColorCodes(line: string,): string {
        return withoutColorCodes(line,);
      },)
      .join('\n',),
    tiers: FUZZ_FAILING_LINE_MARK_TIERS,
  },);
}

//endregion Reading a fuzz failure

//region Running the fuzz tasks of one job

/**
 Runs each fuzz task of one job, one after another, each after what it needs.

 @param addresses - the job's tasks, in the order they run

 @param cwd - the checkout root

 @param deadline - the moment after which no further task starts, in milliseconds since the epoch

 @param now - reads the moment

 @param needs - the needs data

 @param crateFolders - the folders that hold a crate, whose locked dependencies are fetched before their tasks

 @param runNeed - meets one need that is no task

 @param runTask - runs one task

 @param freeSpace - reads the free space the log names after each task

 @param print - where the job's lines go

 @param printError - where the job's error lines go

 @returns what became of each task

 @example
 ```ts
 await runFuzzTasks({ addresses: ['//package/css/core-edit.fuzz:fuzz'], cwd: process.cwd() });
 ```
 */
export async function runFuzzTasks({
  addresses,
  cwd,
  deadline,
  now,
  needs = FUZZ_TASK_NEEDS,
  crateFolders,
  runNeed,
  runTask,
  freeSpace,
  print,
  printError,
}: {
  readonly addresses: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly needs?: readonly ContainerTestNeed[];
  readonly crateFolders?: ReadonlySet<string>;
  readonly runNeed?: (request: {
    readonly word: string;
    readonly folder: string;
    readonly cwd: string;
  },) => Promise<PackageTestRun>;
  readonly runTask?: ContainerTaskRunner;
  readonly freeSpace?: (cwd: string,) => Promise<string>;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly ContainerTaskOutcome[]> {
  return await runContainerTasks({
    addresses,
    cwd,
    ...(deadline === undefined ? {} : { deadline, }),
    ...(now === undefined ? {} : { now, }),
    needs,
    ...(crateFolders === undefined ? {} : { crateFolders, }),
    ...(runNeed === undefined ? {} : { runNeed, }),
    ...(runTask === undefined ? {} : { runTask, }),
    ...(freeSpace === undefined ? {} : { freeSpace, }),
    ...(print === undefined ? {} : { print, }),
    ...(printError === undefined ? {} : { printError, }),
    timeLineName: 'fuzz-task-time',
    listedMillisecondsOf: function listedOfTask(address: string,): number {
      return FUZZ_TASK_MILLISECONDS[address] ?? DEFAULT_FUZZ_TASK_MILLISECONDS;
    },
    failingLines: fuzzFailingLinesOf,
  },);
}

/**
 The fuzz job's last lines: how many tasks passed, and each red one with why and the lines that say what failed.

 @param outcomes - what became of each task

 @returns the lines

 @example
 ```ts
 fuzzSummaryLinesOf({ outcomes: [] }); // ['0 fuzz task(s) passed, 0 red']
 ```
 */
export function fuzzSummaryLinesOf({
  outcomes,
}: {
  readonly outcomes: readonly ContainerTaskOutcome[];
},): readonly string[] {
  return containerSummaryLinesOf({
    outcomes,
    subject: 'fuzz task',
  },);
}

//endregion Running the fuzz tasks of one job
