/**
 The Rust tests check of `.github/workflows/push-checks.yml`: each crate of a shard is fetched and tested once, one after
 another.

 A crate that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next push tests it again even when it changed nothing. A crate the run had no time left to start is carried
 the same way.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { fetchPackage, } from './cargo-fetch-locked-package.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-run.ts';
import {
  limitOf,
  otherCrateFetchesNeededBy,
  prerequisiteOf,
  prerequisiteTasksOf,
} from './ci-push-checks-rust-tests-leg-needs.ts';
import {
  neededStepsMetOnce,
  type NeededStepRunner,
} from './ci-push-checks-needed-steps-met-once.ts';
import {
  stepsNeededBy,
  type NeededStep,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import {
  redReasonOf,
  runNeededStep,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  RUST_JOB_PREREQUISITES,
  type RustJobPrerequisite,
} from './ci-push-checks-rust-job-prerequisites.data.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import {
  crateFailingLinesOf,
  crateRedReasonOf,
  runCrateTest,
} from './ci-push-checks-rust-tests-task.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import type { ProgramResult, } from './github-actions-step-support-program.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import * as rustTimes from './ci-push-checks-rust-tests-times.data.ts';
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Constants

//endregion Constants

//region What a run reads and does

/**
 What became of one crate of a shard: a package's outcome without the tasks that run it again, which the step that
 publishes them reads from the crate's `BUILD` file.
 */
export type CrateTestOutcome = Omit<PackageTestOutcome, 'redTasks'>;

/**
 Fetches one crate's dependencies, locked to its manifest unless told otherwise.
 */
export type CrateFetcher = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly locked?: boolean;
},) => Promise<ProgramResult>;

/**
 Runs one crate's test task.
 */
export type CrateTestRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
},) => Promise<PackageTestRun>;

/**
 Fetches one crate's dependencies, printing what cargo prints.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param locked - whether Cargo refuses to change the manifest's `Cargo.lock`

 @returns cargo's status and output

 @example
 ```ts
 await fetchCrate({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function fetchCrate({
  folder,
  cwd,
  locked = true,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly locked?: boolean;
},): Promise<ProgramResult> {
  return await fetchPackage({
    folder,
    cwd,
    run: runProgram,
    locked,
  },);
}

//endregion What a run reads and does

//region Testing the crates of one shard

/**
 The first step one crate needs before its tests that failed, or nothing when each of them ended well.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param needs - the needs data

 @param prerequisite - the tasks and time limit a job gives this crate beyond every crate's, when it needs them

 @param runNeeded - meets one step, once a run however many crates need it

 @returns why the tests cannot run, and what the step printed, or nothing

 @example
 ```ts
 await failedStepOf({ folder: 'package/file-enforcer/cli', cwd: process.cwd(), needs, prerequisite: NOTHING_FOUND, runNeeded });
 ```
 */
async function failedStepOf({
  folder,
  cwd,
  needs,
  prerequisite,
  runNeeded,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly needs: readonly PackageRunnerNeed[];
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly runNeeded: NeededStepRunner;
},): Promise<Absence<{
  readonly reason: string;
  readonly output: string;
}>> {
  /**
   The tasks the crate's prerequisite names, none for a crate without one or one whose tests run on the runner.
   */
  const prerequisiteTasks = prerequisiteTasksOf({
    prerequisite,
    job: process.env
      .GITHUB_JOB
      ?? '',
  },);
  /**
   The tasks that build what the crate's own targets need, then what its tests need beyond that.
   */
  const steps: readonly NeededStep[] = [
    ...prerequisiteTasks.map(function stepOfTask(target: string,): NeededStep {
      return {
        kind: 'task',
        target,
      };
    },),
    ...stepsNeededBy({
      folder,
      needs,
    },),
  ];
  /* oxlint-disable eslint/no-await-in-loop -- a task may build what the next one uses, so they run in order. */
  for (const step of steps) {
    /**
     What the step left.
     */
    const run = await runNeeded({
      step,
      cwd,
      ...limitOf(prerequisite,),
    },);
    /**
     Why it is red, or an empty string.
     */
    const reason = redReasonOf({ run, },);
    if (reason !== '') return present({
      reason: `${step.target}, which its tests need, failed: ${reason}`,
      output: run.output,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return NOTHING_FOUND;
}

/**
 How a failed fetch names the dependencies it could not fetch.

 @param fetch - the crate and whether its fetch was locked

 @param own - the crate whose tests were being prepared

 @returns the reason's subject

 @example
 ```ts
 dependenciesSubjectOf({ fetch: { folder: 'package/a/core-rust', locked: true }, own: 'package/a/core-rust' }); // 'its locked dependencies'
 ```
 */
function dependenciesSubjectOf({
  fetch,
  own,
}: {
  readonly fetch: { readonly folder: string; readonly locked: boolean; };
  readonly own: string;
},): string {
  if (fetch.folder === own) return fetch.locked ? 'its locked dependencies' : 'its dependencies';
  return fetch.locked ? `the locked dependencies of ${fetch.folder}` : `the dependencies of ${fetch.folder}`;
}

/**
 Fetches the dependencies one crate's tests read: its own locked ones, and those of every other crate or fixture manifest its needs name.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param fetch - fetches one crate's dependencies

 @param needs - the needs data

 @param print - where cargo's lines of a failed fetch go

 @returns why the tests cannot run, when a fetch failed

 @example
 ```ts
 await failedFetchOf({ folder: 'package/a/core-rust', cwd: process.cwd(), fetch: fetchCrate, needs: [], print: say });
 ```
 */
async function failedFetchOf({
  folder,
  cwd,
  fetch,
  needs,
  print,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly needs: readonly PackageRunnerNeed[];
  readonly print: (line: string,) => void;
},): Promise<Absence<string>> {
  /**
   Every crate to fetch, the crate's own locked dependencies first.
   */
  const fetches = [{
    folder,
    locked: true,
  }, ...otherCrateFetchesNeededBy({
    folder,
    needs,
  },),];
  /* oxlint-disable eslint/no-await-in-loop -- cargo holds one lock on its registry, so fetches go one after another. */
  for (const wanted of fetches) {
    /**
     What fetching the dependencies left.
     */
    const fetched = await fetch({
      folder: wanted.folder,
      cwd,
      locked: wanted.locked,
    },);
    if (fetched.status !== 0) {
      print(fetched.stdout
        .trimEnd(),);
      /**
       Whose dependencies they are, as the reason says it.
       */
      const whose = dependenciesSubjectOf({
        fetch: wanted,
        own: folder,
      },);
      return present(`${whose} could not be fetched: cargo ended with exit status ${String(fetched.status,)}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return NOTHING_FOUND;
}

/**
 What one crate's fetch and tests left.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param fetch - fetches the crate's dependencies

 @param needs - the needs data

 @param prerequisite - the tasks and time limit a job gives this crate beyond every crate's, when it needs them

 @param runNeeded - meets one step the crate's tests need

 @param runTest - runs its test task

 @param print - where the step's lines go

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOfCrate({ folder: 'package/a/core-rust', cwd: process.cwd(), fetch: fetchCrate, needs: [], prerequisite: NOTHING_FOUND, runNeeded: runNeededStep, runTest: runCrateTest, print: say });
 ```
 */
async function outcomeOfCrate({
  folder,
  cwd,
  fetch,
  needs,
  prerequisite,
  runNeeded,
  runTest,
  print,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly needs: readonly PackageRunnerNeed[];
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly runNeeded: NeededStepRunner;
  readonly runTest: CrateTestRunner;
  readonly print: (line: string,) => void;
},): Promise<Omit<CrateTestOutcome, 'milliseconds'>> {
  /**
   Why the dependencies the tests read are not all there, when a fetch failed.
   */
  const unfetched = await failedFetchOf({
    folder,
    cwd,
    fetch,
    needs,
    print,
  },);
  if (unfetched.present) return {
    folder,
    verdict: 'failed',
    reason: unfetched.value,
    failingLines: [],
  };
  /**
   The step before the tests that failed, when one did.
   */
  const before = await failedStepOf({
    folder,
    cwd,
    needs,
    prerequisite,
    runNeeded,
  },);
  if (before.present) return {
    folder,
    verdict: 'failed',
    reason: before.value
      .reason,
    failingLines: crateFailingLinesOf({ output: before.value
      .output, },),
  };
  /**
   What the test task left.
   */
  const run = await runTest({
    folder,
    cwd,
    ...limitOf(prerequisite,),
  },);
  /**
   Why the run is red, or nothing.
   */
  const reason = crateRedReasonOf({ run, },);
  return {
    folder,
    verdict: reason === '' ? 'passed' : 'failed',
    reason,
    failingLines: reason === '' ? [] : crateFailingLinesOf({ output: run.output, },),
  };
}

/**
 Tests each crate of one shard, one after another.

 @param folders - the shard's crate folders, in the order they run

 @param cwd - the checkout root

 @param deadline - the moment after which no further crate starts, in milliseconds since the epoch

 @param now - reads the moment

 @param fetch - fetches one crate's dependencies

 @param needs - the needs data

 @param prerequisites - what some crates need before their targets, and their time limits

 @param runNeeded - meets one step a crate's tests need

 @param runTest - runs one crate's test task

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate

 @example
 ```ts
 await testCrates({ folders: ['package/jsonc-edit/core-rust'], cwd: process.cwd() });
 ```
 */
export async function testCrates({
  folders,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  fetch = fetchCrate,
  needs = CRATE_TEST_RUNNER_NEEDS,
  prerequisites = RUST_JOB_PREREQUISITES,
  runNeeded = runNeededStep,
  runTest = runCrateTest,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly fetch?: CrateFetcher;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly prerequisites?: Readonly<Record<string, RustJobPrerequisite>>;
  readonly runNeeded?: NeededStepRunner;
  readonly runTest?: CrateTestRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly CrateTestOutcome[]> {
  /**
   What became of each crate.
   */
  const outcomes: CrateTestOutcome[] = [];
  /**
   Meets a step two crates need once.
   */
  const runOnce = neededStepsMetOnce(runNeeded,);
  /* oxlint-disable eslint/no-await-in-loop -- the crates share the runner's processors and disk, so they are tested one after another. */
  for (const [at, folder,] of folders.entries()) {
    if (now() >= deadline) {
      /**
       Why a crate the leg had no time left for is red.
       */
      const reason = 'the shard\'s time ran out before it started';
      printError(`::error::${folder} was not looked at: ${reason}`,);
      outcomes.push({
        folder,
        verdict: 'not-looked-at',
        reason,
        failingLines: [],
        milliseconds: 0,
      },);
      continue;
    }
    /**
     When this crate started.
     */
    const startedAt = now();
    print(`::group::${folder}: test (${String(at + 1,)} of ${String(folders.length,)})`,);
    /**
     What became of the crate.
     */
    const outcome = await outcomeOfCrate({
      folder,
      cwd,
      fetch,
      needs,
      prerequisite: prerequisiteOf({
        folder,
        prerequisites,
      },),
      runNeeded: runOnce,
      runTest,
      print,
    },);
    print('::endgroup::',);
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    measuredTime.reportMeasuredTime({
      list: measuredTime.MEASURED_TIME_LISTS
        .rustTests,
      item: folder,
      milliseconds,
      listedMilliseconds: rustTimes.CRATE_TEST_MILLISECONDS[folder] ?? rustTimes.DEFAULT_CRATE_TEST_MILLISECONDS,
      passed: outcome.verdict === 'passed',
    },);
    if (outcome.verdict === 'passed') print(`Passed ${folder} in ${measuredTime.secondsTextOf(milliseconds,)}`,);
    else printError(`::error::${folder} is red: ${outcome.reason} (after ${measuredTime.secondsTextOf(milliseconds,)})`,);
    outcomes.push({
      ...outcome,
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

//endregion Testing the crates of one shard
