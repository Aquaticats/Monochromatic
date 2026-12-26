/**
 The Rust tests check of `.github/workflows/push-checks.yml`: each crate of a shard is fetched and tested once, one after
 another.

 A crate that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next push tests it again even when it changed nothing. A crate the run had no time left to start is carried
 the same way.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { fetchLockedPackage, } from './cargo-fetch-locked-package.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-run.ts';
import {
  limitOf,
  otherCratesNeededBy,
  prerequisiteOf,
} from './ci-push-checks-rust-tests-leg-needs.ts';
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
import {
  runProgram,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region What a run reads and does

/**
 What became of one crate of a shard: a package's outcome without the tasks that run it again, which the step that
 publishes them reads from the crate's `BUILD` file.
 */
export type CrateTestOutcome = Omit<PackageTestOutcome, 'redTasks'>;

/**
 Fetches one crate's locked dependencies.
 */
export type CrateFetcher = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<ProgramResult>;

/**
 Meets one step a crate's tests need before they start.
 */
export type NeededStepRunner = (request: {
  readonly step: NeededStep;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
},) => Promise<PackageTestRun>;

/**
 Runs one crate's test task.
 */
export type CrateTestRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
},) => Promise<PackageTestRun>;

/**
 Fetches one crate's locked dependencies, printing what cargo prints.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns cargo's status and output

 @example
 ```ts
 await fetchCrate({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function fetchCrate({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<ProgramResult> {
  return await fetchLockedPackage({
    folder,
    cwd,
    run: runProgram,
  },);
}

//endregion What a run reads and does

//region Testing the crates of one shard

/**
 Whether one crate's prerequisite names the job in which its tests run on the runner.

 @param prerequisite - the crate's prerequisite

 @returns whether the job matches its host-build job and one is named

 @internal
 */
function hostBuildInThisJob(prerequisite: RustJobPrerequisite,): boolean {
  if (prerequisite.hostBuildJob === undefined) return false;
  return process.env.GITHUB_JOB === prerequisite.hostBuildJob;
}

/**
 The prerequisite tasks to run, none when the crate has no prerequisite or its tests run on the runner.

 @param prerequisite - the crate's prerequisite, when it has one

 @param hostBuild - whether the tests run on the runner in this job

 @returns the task targets in order

 @internal
 */
function prerequisiteTasksOf({
  prerequisite,
  hostBuild,
}: {
  readonly prerequisite: Absence<RustJobPrerequisite>;
  readonly hostBuild: boolean;
},): readonly string[] {
  if (!prerequisite.present) return [];
  if (hostBuild) return [];
  return prerequisite.value.tasks;
}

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
   Whether the crate's tests run on the runner in this job, which leaves its container-only prerequisite tasks out.
   */
  const hostBuild = prerequisite.present && hostBuildInThisJob(prerequisite.value);
  /**
   The tasks the crate's prerequisite names, none for a crate without one or one whose tests run on the runner.
   */
  const prerequisiteTasks = prerequisiteTasksOf({
    prerequisite,
    hostBuild,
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
 Fetches the locked dependencies one crate's tests read: its own, and those of the other crates its needs name.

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
   The other crates the needs name.
   */
  const others = otherCratesNeededBy({
    folder,
    needs,
  },);
  /* oxlint-disable eslint/no-await-in-loop -- cargo holds one lock on its registry, so fetches go one after another. */
  for (const wanted of [
    folder,
    ...others,
  ]) {
    /**
     What fetching the locked dependencies left.
     */
    const fetched = await fetch({
      folder: wanted,
      cwd,
    },);
    if (fetched.status !== 0) {
      print(fetched.stdout
        .trimEnd(),);
      /**
       Whose dependencies they are, as the reason says it.
       */
      const whose = wanted === folder ? 'its locked dependencies' : `the locked dependencies of ${wanted}`;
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
   The steps already met, so a step two crates need runs once.
   */
  const met = new Map<string, Promise<PackageTestRun>>();
  /**
   Meets one step, or answers with what meeting it left before.

   @param request - the step and the checkout root

   @returns what it left

   @example
   ```ts
   await runOnce({ step: { kind: 'task', target: '//package/a/core:build' }, cwd: process.cwd() });
   ```
   */
  function runOnce(request: {
    readonly step: NeededStep;
    readonly cwd: string;
  },): Promise<PackageTestRun> {
    /**
     The step's kind and target, which name it.
     */
    const {
      kind,
      target,
    } = request.step;
    /**
     What names the step.
     */
    const key = `${kind}:${target}`;
    /**
     The run an earlier crate asked for.
     */
    const held = met.get(key,);
    if (held !== undefined) return held;
    /**
     This step's own run.
     */
    const run = runNeeded(request,);
    met.set(
      key,
      run,
    );
    return run;
  }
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
    /**
     The time in seconds, for the run's line.
     */
    const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
    print(`rust-test-time ${folder} ${String(milliseconds,)}`,);
    if (outcome.verdict === 'passed') print(`Passed ${folder} in ${seconds} s`,);
    else printError(`::error::${folder} is red: ${outcome.reason} (after ${seconds} s)`,);
    outcomes.push({
      ...outcome,
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

//endregion Testing the crates of one shard
