/**
 The package tests check of `.github/workflows/push-checks.yml`: for each package of a shard, the tasks its needs name
 are run, the workspace packages whose built output it imports are built, the package is built as its `buildAndTest`
 target would, and its TypeScript type check, its `test.unit` target and each of its other test, check and verify tasks
 are run once.

 A package that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next push looks at it again even when it changed nothing. A package the run had no time left to start is
 carried the same way: it was not looked at, which is neither a pass nor a finding of the package.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  availableParallelism,
  totalmem,
} from 'node:os';

import { oxlintBuildNeeds, } from './ci-push-checks-oxlint-build-needs.ts';
import {
  runBuildTask,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import type {
  PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import {
  outcomeOf,
  packageTargetsOf,
  type NeededStepRunner,
  type PackageTargetsReader,
  type PackageTestOutcome,
  type ShardTools,
} from './ci-push-checks-package-tests-one-package.ts';
import type {
  PackageOwnBuild,
  PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import {
  leftOutAddressesOf,
} from './ci-push-checks-package-tests-targets.ts';
import {
  runPackageTask,
  runPackageTasks,
  type PackageTaskRunner,
  type PackageTasksRunner,
} from './ci-push-checks-package-tests-other-task.ts';
import {
  runPackageTestFiles,
  type PackageTestFilesRunner,
} from './ci-push-checks-package-test-files-run.ts';
import {
  runNeededStep,
  runPackageTest,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
import { shardToolsOf, } from './ci-push-checks-package-tests-shard-tools.ts';
import {
  packageTestWorksOf,
  workKeyOf,
  type PackageTestWork,
} from './ci-push-checks-package-test-parts-of-packages.ts';
import {
  PACKAGE_TEST_OWN_BUILDS,
  PACKAGE_TEST_RUNNER_NEEDS,
} from './ci-push-checks-tested-package-runner-needs.data.ts';
import { OTHER_CHECKS_TASKS, } from './ci-push-checks-plan-package-inputs.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import { packagesAtOnceOf, } from './ci-push-checks-package-tests-at-once.ts';
import { PACKAGE_TEST_RUNS_ALONE, } from './ci-push-checks-package-tests-run-alone.data.ts';
import type { OutputWriter, } from './ci-push-checks-package-tests-task.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

export type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The packages whose tests need the machine alone.
 */
const RUNS_ALONE: ReadonlySet<string> = new Set(PACKAGE_TEST_RUNS_ALONE.map(function folderOf(entry,): string {
  return entry.folder;
},),);

//endregion Constants

//region Testing the packages of one shard

/**
 Builds, type checks and tests each package of one shard, as many at once as the machine's processors and memory hold,
 with each package's output printed as one group when it ends.

 @param folders - the shard's package folders, in the order they run

 @param works - the shard's work items, a whole package or one part of it, or nothing to run each folder whole

 @param cwd - the checkout root

 @param deadline - the moment after which no further package starts, in milliseconds since the epoch

 @param now - reads the moment

 @param processors - whole processors the machine has, read from the machine at run time

 @param totalMemoryBytes - the machine's memory in bytes, read from the machine at run time

 @param needsOf - reads what a package's imports need

 @param runBuild - builds one package

 @param targetsOf - reads what a package's `BUILD` file declares

 @param needs - what packages need before their tests

 @param ownBuilds - the packages not built by their own `build` target

 @param runNeeded - runs one task, or pulls one image, a package needs

 @param leftOutAddresses - the Pants addresses of the tasks this check leaves alone

 @param runTypeCheck - runs one package's type check task

 @param runTest - runs one package's unit test task

 @param runTestFiles - runs one part of a package's unit test files

 @param runWindowTest - runs one package's window test task

 @param runTestTask - runs one of a package's other test tasks

 @param runTestTasks - runs several of a package's other test or lint tasks together in one Pants call

 @param reportMeasuredTime - reports a package's measured time when the pool ran one package at a time

 @param aloneOf - whether a package's tests need the machine alone

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each package

 @example
 ```ts
 await testPackages({ folders: ['package/or-throw/core'], cwd: process.cwd() });
 ```
 */
export async function testPackages({
  folders,
  works,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  processors = availableParallelism(),
  totalMemoryBytes = totalmem(),
  needsOf = oxlintBuildNeeds,
  runBuild = runBuildTask,
  targetsOf = packageTargetsOf,
  needs = PACKAGE_TEST_RUNNER_NEEDS,
  ownBuilds = PACKAGE_TEST_OWN_BUILDS,
  runNeeded = runNeededStep,
  leftOutAddresses = leftOutAddressesOf({
    otherChecksTasks: OTHER_CHECKS_TASKS,
    exemptions: PACKAGE_TEST_EXEMPTIONS,
  },),
  runTypeCheck = runNeededStep,
  runTest = runPackageTest,
  runTestFiles = runPackageTestFiles,
  runWindowTest = runNeededStep,
  runTestTask = runPackageTask,
  runTestTasks = runPackageTasks,
  reportMeasuredTime = measuredTime.reportMeasuredTime,
  aloneOf,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly works?: readonly PackageTestWork[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly processors?: number;
  readonly totalMemoryBytes?: number;
  readonly needsOf?: PackageNeedsReader;
  readonly runBuild?: OxlintTaskRunner;
  readonly targetsOf?: PackageTargetsReader;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly ownBuilds?: readonly PackageOwnBuild[];
  readonly runNeeded?: NeededStepRunner;
  readonly leftOutAddresses?: ReadonlySet<string>;
  readonly runTypeCheck?: NeededStepRunner;
  readonly runTest?: PackageTestRunner;
  readonly runTestFiles?: PackageTestFilesRunner;
  readonly runWindowTest?: NeededStepRunner;
  readonly runTestTask?: PackageTaskRunner;
  readonly runTestTasks?: PackageTasksRunner;
  readonly reportMeasuredTime?: (request: {
    readonly list: string;
    readonly item: string;
    readonly milliseconds: number;
    readonly listedMilliseconds: number;
    readonly passed: boolean;
  },) => void;
  readonly aloneOf?: (folder: string,) => boolean;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly PackageTestOutcome[]> {
  /**
   The work items this shard runs.
   */
  const shardWorks: readonly PackageTestWork[] = works
    ?? folders.flatMap(function worksOfFolder(folder: string,): readonly PackageTestWork[] {
      return packageTestWorksOf({
        folder,
        cwd,
      },);
    },);
  /**
   What this shard tests with.
   */
  const tools: ShardTools = shardToolsOf({
    cwd,
    now,
    needsOf,
    runBuild,
    targetsOf,
    needs,
    ownBuilds,
    runNeeded,
    leftOutAddresses,
    runTypeCheck,
    runTest,
    runTestFiles,
    runWindowTest,
    runTestTask,
    runTestTasks,
    print,
  },);
  /**
   How many packages run at once on this machine.
   */
  const atOnce = packagesAtOnceOf({
    processors,
    totalMemoryBytes,
  },);
  /**
   Whether a package's tests need the machine alone.
   */
  const runsAlone = aloneOf ?? function needsAlone(folder: string,): boolean {
    return RUNS_ALONE.has(folder,);
  };
  /**
   How many packages hold a slot now, how many wait for a turn alone, and whether one runs alone now.
   */
  const state = {
    activeCount: 0,
    waitingAloneCount: 0,
    aloneRunning: false,
  };
  /**
   Resolves the packages waiting for their turn to start.
   */
  const turnWaiters: (() => void)[] = [];
  /**
   Wakes every package waiting for a turn to start.
   */
  function wakeTurnWaiters(): void {
    for (const resolve of turnWaiters.splice(0,)) resolve();
  }
  /**
   The outcome of a package or part the deadline left unstarted.

   @param folder - the package folder

   @param partLabel - the part's label in lines, empty for a whole package

   @param partFields - the part fields the outcome carries

   @returns its red outcome

   @example
   ```ts
   notLookedAt({ folder: 'package/a/core', partLabel: '', partFields: {} });
   ```
   */
  function notLookedAt({
    folder,
    partLabel,
    partFields,
  }: {
    readonly folder: string;
    readonly partLabel: string;
    readonly partFields: {
      readonly partIndex?: number;
      readonly partCount?: number;
      readonly files?: readonly string[];
    };
  },): PackageTestOutcome {
    /**
     Why a package or part the leg had no time left for is red.
     */
    const reason = 'the shard\'s time ran out before it started';
    printError(`::error::${folder}${partLabel} was not looked at: ${reason}`,);
    return {
      folder,
      verdict: 'not-looked-at',
      reason,
      failingLines: [],
      redTasks: [],
      ...partFields,
      milliseconds: 0,
    };
  }
  /**
   What became of each package or part, in the work items' order.
   */
  const outcomes = await runInBoundedPool({
    items: shardWorks,
    atOnce,
    run: async function runOneWork(
      work: PackageTestWork,
      at: number,
    ): Promise<PackageTestOutcome> {
      /**
       The package folder of this work item.
       */
      const { folder, } = work;
      /**
       Whether this work item is one part of a package divided by time.
       */
      const split = work.partCount > 1;
      /**
       The part's label in lines, empty for a whole package.
       */
      const partLabel = split ? ` part ${String(work.partIndex,)}/${String(work.partCount,)}` : '';
      /**
       The part fields an outcome carries, none for a whole package.
       */
      const partFields = split
        ? {
          partIndex: work.partIndex,
          partCount: work.partCount,
          files: work.files,
        }
        : {};
      if (now() >= deadline) return notLookedAt({
        folder,
        partLabel,
        partFields,
      },);
      /**
       Whether this package must run while no other package runs.
       */
      const isAlone = runsAlone(folder,);
      if (isAlone) state.waitingAloneCount += 1;
      /**
       Whether this package may start now.
       */
      const turnAllowed = isAlone
        ? function aloneTurn(): boolean {
          return (state.activeCount === 0) && (!state.aloneRunning);
        }
        : function sharedTurn(): boolean {
          return (!state.aloneRunning) && (state.waitingAloneCount === 0);
        };
      /* oxlint-disable eslint/no-await-in-loop -- it waits for every running package to end before it may start. */
      while (!turnAllowed()) {
        /**
         The promise that wakes this package when a running package ends.
         */
        const turn = Promise.withResolvers<void>();
        turnWaiters.push(turn.resolve,);
        await turn.promise;
      }
      /* oxlint-enable eslint/no-await-in-loop */
      if (isAlone) {
        state.waitingAloneCount -= 1;
        if (now() >= deadline) {
          wakeTurnWaiters();
          return notLookedAt({
            folder,
            partLabel,
            partFields,
          },);
        }
        state.aloneRunning = true;
      }
      else if (now() >= deadline) {
        wakeTurnWaiters();
        return notLookedAt({
          folder,
          partLabel,
          partFields,
        },);
      }
      state.activeCount += 1;
      /**
       When this work item started.
       */
      const startedAt = now();
      /**
       The title of this package's one group.
       */
      const title = `${folder}${partLabel} (${String(at + 1,)} of ${String(shardWorks.length,)})`;
      /**
       The complete lines of this package's output, kept apart from every other package's.
       */
      const buffered: string[] = [];
      /**
       The line that has not ended yet.
       */
      const pending = { text: '', };
      /**
       Appends raw text to this package's output.

       @param text - the output text

       @example
       ```ts
       append('a line\n');
       ```
       */
      function append(text: string,): void {
        pending.text += text;
        /**
         The lines between this package's line breaks.
         */
        const lines = pending.text.split('\n',);
        pending.text = lines.pop() ?? '';
        for (const line of lines) buffered.push(line,);
      }
      /**
       Appends one line and its break to this package's output.

       @param line - the line's text

       @example
       ```ts
       appendLine('Passed package/a/core');
       ```
       */
      function appendLine(line: string,): void {
        append(`${line}\n`,);
      }
      /**
       What this package runs with, its output kept in its own group.
       */
      const itemTools: ShardTools = {
        ...tools,
        print: appendLine,
        write: append,
      };
      /**
       Whether this package's group has been printed and its slot released.
       */
      const released = { done: false, };
      /**
       Prints this package's group, releases its slot and wakes waiting packages.

       @example
       ```ts
       release();
       ```
       */
      function release(): void {
        if (released.done) return;
        released.done = true;
        if (isAlone) state.aloneRunning = false;
        state.activeCount -= 1;
        if (pending.text !== '') {
          buffered.push(pending.text,);
          pending.text = '';
        }
        print(`::group::${title}`,);
        for (const line of buffered) print(line,);
        print('::endgroup::',);
        wakeTurnWaiters();
      }
      /**
       Releases the package's slot and prints its group however its run ends.
       */
      using _workCleanup = {
        [Symbol.dispose](): void {
          release();
        },
      };
      if (split) appendLine(`part-files ${workKeyOf(work,)} ${work.files
        .join(' ',)}`,);
      /**
       What became of the package or part.
       */
      const outcome = await outcomeOf({
        folder,
        tools: itemTools,
        work,
      },);
      release();
      /**
       How long it took.
       */
      const milliseconds = now() - startedAt;
      /**
       The time in seconds, for the run's line.
       */
      const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
      if (split) {
        if (atOnce === 1) {
          for (const warning of [measuredTime.farLongerThanListedWarning({
            item: `${folder}${partLabel}`,
            listedMilliseconds: work.milliseconds,
            measuredMilliseconds: milliseconds,
          },),]) {
            if (warning !== '') printError(warning,);
          }
        }
      }
      else if (atOnce === 1) {
        reportMeasuredTime({
          list: measuredTime.MEASURED_TIME_LISTS
            .packageTests,
          item: folder,
          milliseconds,
          listedMilliseconds: work.milliseconds,
          passed: outcome.verdict === 'passed',
        },);
      }
      if (outcome.verdict === 'passed') print(`Passed ${folder}${partLabel} in ${seconds} s`,);
      else printError(`::error::${folder}${partLabel} is red: ${outcome.reason} (after ${seconds} s)`,);
      return {
        ...outcome,
        milliseconds,
      };
    },
  },);
  return outcomes;
}
