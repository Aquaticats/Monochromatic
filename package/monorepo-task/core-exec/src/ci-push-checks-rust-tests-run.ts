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
  legNeedsOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import {
  redReasonOf,
  runTestTask,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  CRATE_TEST_PREREQUISITES,
  CRATE_TEST_RUNNER_NEEDS,
  type CrateTestPrerequisite,
} from './ci-push-checks-rust-tests-runner-needs.data.ts';
import {
  crateFailingLinesOf,
  crateRedReasonOf,
  runCrateTest,
} from './ci-push-checks-rust-tests-task.ts';
import { systemLibrariesFor, } from './ci-push-checks-system-libraries.ts';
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
 Fetches one crate's locked dependencies.
 */
export type CrateFetcher = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<ProgramResult>;

/**
 Runs one task that has to run before a crate's tests.
 */
export type TaskRunner = (request: {
  readonly task: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 Runs one crate's test task.
 */
export type CrateTestRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 What one leg needs of the runner.
 */
export type CrateLegNeeds = {
  /**
   Whether a crate of the leg needs a lingering user manager.
   */
  readonly userManager: boolean;
  /**
   The repository tools to install.
   */
  readonly tools: readonly string[];
  /**
   The Ubuntu packages to install.
   */
  readonly libraries: readonly string[];
};

/**
 The tool every leg needs: the runner of the tests.
 */
const TEST_RUNNER_TOOL = 'nextest';

/**
 What the crates of one leg need of the runner: the Ubuntu packages their compile needs, which are the closure check's own,
 and what their tests need beyond that.

 @param folders - the leg's crate folders

 @param needs - what tests need beyond the compile

 @returns the leg's needs, each once

 @example
 ```ts
 crateLegNeedsOf({ folders: ['package/terminal/app'], needs: CRATE_TEST_RUNNER_NEEDS });
 ```
 */
export function crateLegNeedsOf({
  folders,
  needs = CRATE_TEST_RUNNER_NEEDS,
}: {
  readonly folders: readonly string[];
  readonly needs?: readonly PackageRunnerNeed[];
},): CrateLegNeeds {
  /**
   What the crates' tests need beyond their compile.
   */
  const testNeeds = legNeedsOf({
    folders,
    needs,
  },);
  return {
    userManager: testNeeds.userManager,
    tools: [...new Set([
      TEST_RUNNER_TOOL,
      ...testNeeds.tools,
    ],),],
    libraries: [...new Set([
      ...systemLibrariesFor({ packages: folders, },),
      ...testNeeds.aptPackages,
    ],),],
  };
}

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
async function fetchCrate({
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
 The first task that has to run before one crate's tests and failed, or nothing when each of them ended well.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param prerequisites - the tasks that run before a crate's tests

 @param runBefore - runs one such task

 @returns why the tests cannot run, and what the task printed, or nothing

 @example
 ```ts
 await failedPrerequisiteOf({ folder: 'package/file-enforcer/cli', cwd: process.cwd(), prerequisites, runBefore });
 ```
 */
async function failedPrerequisiteOf({
  folder,
  cwd,
  prerequisites,
  runBefore,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly prerequisites: readonly CrateTestPrerequisite[];
  readonly runBefore: TaskRunner;
},): Promise<Absence<{
  readonly reason: string;
  readonly output: string;
}>> {
  /* oxlint-disable eslint/no-await-in-loop -- a task may build what the next one uses, so they run in order. */
  for (const prerequisite of prerequisites) {
    if (prerequisite.folder !== folder) continue;
    /**
     What the task left.
     */
    const run = await runBefore({
      task: prerequisite.task,
      cwd,
    },);
    /**
     Why it is red, or an empty string.
     */
    const reason = redReasonOf({ run, },);
    if (reason !== '') return present({
      reason: `${prerequisite.task}, which its tests need, failed: ${reason.replace(
        'its test task',
        'the task',
      )}`,
      output: run.output,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return NOTHING_FOUND;
}

/**
 What one crate's fetch and tests left.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param fetch - fetches the crate's dependencies

 @param prerequisites - the tasks that run before a crate's tests

 @param runBefore - runs one such task

 @param runTest - runs its test task

 @param print - where the step's lines go

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOfCrate({ folder: 'package/a/core-rust', cwd: process.cwd(), fetch: fetchCrate, prerequisites: [], runBefore: runTestTask, runTest: runCrateTest, print: say });
 ```
 */
async function outcomeOfCrate({
  folder,
  cwd,
  fetch,
  prerequisites,
  runBefore,
  runTest,
  print,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly prerequisites: readonly CrateTestPrerequisite[];
  readonly runBefore: TaskRunner;
  readonly runTest: CrateTestRunner;
  readonly print: (line: string,) => void;
},): Promise<Omit<PackageTestOutcome, 'milliseconds'>> {
  /**
   What fetching the locked dependencies left.
   */
  const fetched = await fetch({
    folder,
    cwd,
  },);
  if (fetched.status !== 0) {
    print(fetched.stdout
      .trimEnd(),);
    return {
      folder,
      verdict: 'failed',
      reason: `its locked dependencies could not be fetched: cargo ended with exit status ${String(fetched.status,)}`,
      failingLines: [],
    };
  }
  /**
   The task before the tests that failed, when one did.
   */
  const before = await failedPrerequisiteOf({
    folder,
    cwd,
    prerequisites,
    runBefore,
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

 @param prerequisites - the tasks that run before a crate's tests

 @param runBefore - runs one such task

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
  prerequisites = CRATE_TEST_PREREQUISITES,
  runBefore = runTestTask,
  runTest = runCrateTest,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly fetch?: CrateFetcher;
  readonly prerequisites?: readonly CrateTestPrerequisite[];
  readonly runBefore?: TaskRunner;
  readonly runTest?: CrateTestRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly PackageTestOutcome[]> {
  /**
   What became of each crate.
   */
  const outcomes: PackageTestOutcome[] = [];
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
      prerequisites,
      runBefore,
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
