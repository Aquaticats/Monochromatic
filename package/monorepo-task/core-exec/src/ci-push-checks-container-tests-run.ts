/**
 The container tests check of `.github/workflows/push-checks.yml`: each task of a matrix job run once through Pants, one
 after another, after what it needs.

 A task that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next night runs it again even when it reads nothing changed. A task the job had no time left to start is
 carried the same way. A task whose package needs something that failed is red with that need named.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { statfs, } from 'node:fs/promises';

import { fetchLockedPackage, } from './cargo-fetch-locked-package.ts';
import {
  CONTAINER_TEST_NEEDS,
  TASK_NEED,
  type ContainerTestNeed,
} from './ci-push-checks-container-tests.data.ts';
import {
  CACHYOS_IMAGE_NEED,
  CRATES_NEED,
  stepsBeforeTask,
} from './ci-push-checks-container-tests-needs.ts';
import { folderOfTask, } from './ci-push-checks-container-tests-targets.ts';
import {
  failingLinesOf,
  redReasonOf,
  runNeededStep,
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  crateFailingLinesOf,
  testsRunOf,
} from './ci-push-checks-rust-tests-task.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 The longest one task may run before it is stopped: past the longest timeout a `BUILD` file gives a container task.
 */
const TASK_LIMIT_MILLISECONDS = 3_900_000;

/**
 The program that names that image.
 */
const CACHYOS_RESOLVER = 'package/test-harness/core-matrix/src/bin/cachyos-image.ts';

/**
 What starts the line that program prints for a build argument.
 */
const CACHYOS_ARGUMENT = 'CACHYOS_IMAGE=';

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many bytes one gibibyte holds.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

//endregion Constants

//region What a job runs

/**
 What became of one task.
 */
export type ContainerTaskOutcome = {
  /**
   The task's Pants address.
   */
  readonly address: string;
  /**
   Whether it passed, failed or was not started.
   */
  readonly verdict: 'passed' | 'failed' | 'not-looked-at';
  /**
   Why it is red, or an empty string.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   How long it and what it alone needed took.
   */
  readonly milliseconds: number;
};

/**
 Runs one Pants task and answers what it left.
 */
export type ContainerTaskRunner = (request: {
  readonly address: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 Meets one need that is no task: a crate's fetch or the CachyOS image.
 */
export type ContainerNeedRunner = (request: {
  readonly word: string;
  readonly folder: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 Runs one task through Pants, stopping it at the limit.

 @param address - the task's address

 @param cwd - the checkout root

 @returns its status and output

 @example
 ```ts
 await runContainerTask({ address: '//package/a/core:test.container', cwd: process.cwd() });
 ```
 */
async function runContainerTask({
  address,
  cwd,
}: {
  readonly address: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: address, },),
    cwd,
    limitMilliseconds: TASK_LIMIT_MILLISECONDS,
  },);
}

/**
 Fetches one crate's locked dependencies, or pulls the CachyOS image the runner's processor supports.

 @param word - the need

 @param folder - the package the need is for, which names the image in the resolver's refusal

 @param cwd - the checkout root

 @returns what the programs left

 @example
 ```ts
 await meetNeed({ word: 'crates:package/a/core-rust', folder: 'package/a/core', cwd: process.cwd() });
 ```
 */
async function meetNeed({
  word,
  folder,
  cwd,
}: {
  readonly word: string;
  readonly folder: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  if (word === CACHYOS_IMAGE_NEED) {
    /**
     The resolver's answer.
     */
    const resolved = await runStreamed({
      file: 'node',
      args: [
        CACHYOS_RESOLVER,
        '--image-name',
        folder.replaceAll(
          '/',
          '-',
        ),
        '--build-argument',
      ],
      cwd,
    },);
    if (resolved.status !== 0) return resolved;
    /**
     The line that names the image.
     */
    const argument = resolved.output
      .split('\n',)
      .find(function namesImage(line: string,): boolean {
        return line.startsWith(CACHYOS_ARGUMENT,);
      },);
    if (argument === undefined) return {
      status: 1,
      output: resolved.output,
    };
    return await runNeededStep({
      step: {
        kind: 'image',
        target: argument.slice(CACHYOS_ARGUMENT.length,),
      },
      cwd,
    },);
  }
  /**
   What fetching the locked dependencies left.
   */
  const fetched = await fetchLockedPackage({
    folder: word.slice(CRATES_NEED.length,),
    cwd,
    run: runProgram,
  },);
  say(fetched.stdout
    .trimEnd(),);
  return {
    status: fetched.status,
    output: `${fetched.stdout}${fetched.stderr}`,
  };
}

//endregion What a job runs

//region Running the tasks of one job

/**
 The answer of {@link firstFailedNeedOf} when every need ended well.
 */
const EVERY_NEED_MET: unique symbol = Symbol('every need ended well',);

/**
 Meets the needs of one task in order and stops at the first that fails.

 @param steps - the needs, in the order they are met

 @param once - meets one need, or answers with what meeting it left before

 @returns the failed need with what it left, or {@link EVERY_NEED_MET}

 @example
 ```ts
 await firstFailedNeedOf({ steps: [], once }); // EVERY_NEED_MET
 ```
 */
async function firstFailedNeedOf({
  steps,
  once,
}: {
  readonly steps: readonly {
    readonly word: string;
    readonly folder: string;
  }[];
  readonly once: (step: {
    readonly word: string;
    readonly folder: string;
  },) => Promise<PackageTestRun>;
},): Promise<typeof EVERY_NEED_MET | {
  readonly word: string;
  readonly run: PackageTestRun;
}> {
  /* oxlint-disable eslint/no-await-in-loop -- a need may build what the next one uses, so they run in order. */
  for (const step of steps) {
    /**
     What the need left.
     */
    const run = await once(step,);
    if (redReasonOf({ run, },) !== '') return {
      word: step.word,
      run,
    };
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return EVERY_NEED_MET;
}

/**
 The free space of the disk the checkout is on, as the job's log says it.

 @param cwd - the checkout root

 @returns the gibibytes free, with one decimal

 @example
 ```ts
 await freeGibibytesOf(process.cwd()); // '21.4'
 ```
 */
async function freeGibibytesOf(cwd: string,): Promise<string> {
  /**
   The disk's counts.
   */
  const facts = await statfs(cwd,);
  return ((facts.bavail * facts.bsize) / BYTES_PER_GIBIBYTE).toFixed(1,);
}

/**
 Why one task's run is red, or an empty string when it passed: it ended with a status of its own, Pants ran no target, or
 a nextest run of it ran no test.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 containerRedReasonOf({ run: { status: 1, output: '' } }); // 'its test task ended with exit status 1'
 ```
 */
export function containerRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  /**
   What the task's status and Pants say.
   */
  const reason = redReasonOf({ run, },);
  if (reason !== '') return reason;
  /**
   What each nextest run of it ran.
   */
  const counts = testsRunOf({ output: run.output, },);
  return counts.includes(0,) ? 'a nextest run of its task ran no test' : '';
}

/**
 The lines of one red run that say what failed: what Cargo and nextest say first, and what any test says when they are
 silent.

 @param output - everything the run printed

 @param tiers - the words that mark such a line, the surest first

 @returns the lines

 @example
 ```ts
 containerFailingLinesOf({ output: 'Error: no such image' }); // ['Error: no such image']
 ```
 */
export function containerFailingLinesOf({
  output,
  tiers,
}: {
  readonly output: string;
  readonly tiers?: readonly (readonly string[])[];
},): readonly string[] {
  /**
   What Cargo and nextest say.
   */
  const rust = crateFailingLinesOf({ output, },);
  return rust.length > 0 ? rust : failingLinesOf({
    output,
    ...(tiers === undefined ? {} : { tiers, }),
  },);
}

/**
 Reads the lines of one red run that say what failed.
 */
export type FailingLinesReader = (request: { readonly output: string; },) => readonly string[];

/**
 Runs each task of one job, one after another, each after what it needs. A need and a task run once however often they are
 asked for, so a task that another needs is not run again.

 @param addresses - the job's tasks, in the order they run

 @param cwd - the checkout root

 @param deadline - the moment after which no further task starts, in milliseconds since the epoch

 @param now - reads the moment

 @param needs - the needs data

 @param crateFolders - the folders that hold a crate, whose locked dependencies are fetched before their tasks

 @param runNeed - meets one need that is no task

 @param runTask - runs one task

 @param freeSpace - reads the free space the log names after each task

 @param timeLineName - what the log calls one task's measured time line

 @param failingLines - reads the lines of one red run that say what failed

 @param print - where the job's lines go

 @param printError - where the job's error lines go

 @returns what became of each task

 @example
 ```ts
 await runContainerTasks({ addresses: ['//package/a/core:test.container'], cwd: process.cwd() });
 ```
 */
export async function runContainerTasks({
  addresses,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  needs = CONTAINER_TEST_NEEDS,
  crateFolders = new Set<string>(),
  runNeed = meetNeed,
  runTask = runContainerTask,
  freeSpace = freeGibibytesOf,
  timeLineName = 'container-test-time',
  failingLines = containerFailingLinesOf,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly addresses: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly needs?: readonly ContainerTestNeed[];
  readonly crateFolders?: ReadonlySet<string>;
  readonly runNeed?: ContainerNeedRunner;
  readonly runTask?: ContainerTaskRunner;
  readonly freeSpace?: (cwd: string,) => Promise<string>;
  readonly timeLineName?: string;
  readonly failingLines?: FailingLinesReader;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly ContainerTaskOutcome[]> {
  /**
   What each need and task already run left, by its word.
   */
  const ran = new Map<string, Promise<PackageTestRun>>();
  /**
   Runs one need or task, or answers with what running it left before.

   @param word - the need or `task:<address>`

   @param folder - the package it is for

   @returns what it left

   @example
   ```ts
   await once({ word: 'task://package/a/core:build', folder: 'package/a/core' });
   ```
   */
  function once({
    word,
    folder,
  }: {
    readonly word: string;
    readonly folder: string;
  },): Promise<PackageTestRun> {
    /**
     The run an earlier task asked for.
     */
    const held = ran.get(word,);
    if (held !== undefined) return held;
    /**
     This one's own run.
     */
    const run = word.startsWith(TASK_NEED,)
      ? runTask({
        address: word.slice(TASK_NEED.length,),
        cwd,
      },)
      : runNeed({
        word,
        folder,
        cwd,
      },);
    ran.set(
      word,
      run,
    );
    return run;
  }
  /**
   What became of each task.
   */
  const outcomes: ContainerTaskOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tasks share the runner's processors, disk, images and caches, so they run one after another. */
  for (const [at, address,] of addresses.entries()) {
    if (now() >= deadline) {
      /**
       Why a task the job had no time left for is red.
       */
      const reason = 'the job\'s time ran out before it started';
      printError(`::error::${address} was not run: ${reason}`,);
      outcomes.push({
        address,
        verdict: 'not-looked-at',
        reason,
        failingLines: [],
        milliseconds: 0,
      },);
      continue;
    }
    /**
     When this task's needs started.
     */
    const startedAt = now();
    print(`::group::${address} (${String(at + 1,)} of ${String(addresses.length,)})`,);
    /**
     The first need that failed, when one did.
     */
    const failedNeed = await firstFailedNeedOf({
      steps: stepsBeforeTask({
        address,
        needs,
        hasCrate: function hasCrate(folder: string,): boolean {
          return crateFolders.has(folder,);
        },
      },),
      once,
    },);
    /**
     What the task left, or what the need that kept it from starting left.
     */
    const run = failedNeed === EVERY_NEED_MET
      ? await once({
        word: `${TASK_NEED}${address}`,
        folder: folderOfTask(address,),
      },)
      : failedNeed.run;
    /**
     Why it is red, or an empty string.
     */
    const reason = failedNeed === EVERY_NEED_MET
      ? containerRedReasonOf({ run, },)
      : `${failedNeed.word}, which it needs, failed: ${redReasonOf({ run, },)}`;
    print('::endgroup::',);
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    /**
     The time in seconds, for the run's line.
     */
    const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
    print(`${timeLineName} ${address} ${String(milliseconds,)}`,);
    print(`disk free after ${address}: ${await freeSpace(cwd,)} GiB`,);
    if (reason === '') print(`Passed ${address} in ${seconds} s`,);
    else printError(`::error::${address} is red: ${reason} (after ${seconds} s)`,);
    outcomes.push({
      address,
      verdict: reason === '' ? 'passed' : 'failed',
      reason,
      failingLines: reason === '' ? [] : failingLines({ output: run.output, },),
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

/**
 The job's last lines: how many tasks passed, and each red one with why and the lines that say what failed.

 @param outcomes - what became of each task

 @param subject - what the summary calls one task, as `container task`

 @returns the lines

 @example
 ```ts
 containerSummaryLinesOf({ outcomes: [] }); // ['0 container task(s) passed, 0 red']
 ```
 */
export function containerSummaryLinesOf({
  outcomes,
  subject = 'container task',
}: {
  readonly outcomes: readonly ContainerTaskOutcome[];
  readonly subject?: string;
},): readonly string[] {
  /**
   The tasks that are red.
   */
  const red = outcomes.filter(function isRed(outcome: ContainerTaskOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    `${String(outcomes.length - red.length,)} ${subject}(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf(outcome: ContainerTaskOutcome,): readonly string[] {
      return [
        `red ${outcome.address}: ${outcome.reason}`,
        ...outcome.failingLines
          .map(function indented(line: string,): string {
            return `    ${line}`;
          },),
      ];
    },),
  ];
}

//endregion Running the tasks of one job
