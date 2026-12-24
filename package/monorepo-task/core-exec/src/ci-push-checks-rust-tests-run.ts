/**
 The Rust tests check of `.github/workflows/push-checks.yml`: each crate of a shard is fetched and tested once, one after
 another.

 A crate that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next push tests it again even when it changed nothing. A crate the run had no time left to start is carried
 the same way. Each crate's build folder is removed after its tests on a runner, which has not the disk for all of them.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  rm,
  statfs,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { fetchLockedPackage, } from './cargo-fetch-locked-package.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-run.ts';
import {
  legNeedsOf,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';
import { CRATE_TEST_RUNNER_NEEDS, } from './ci-push-checks-rust-tests-runner-needs.data.ts';
import {
  crateFailingLinesOf,
  crateRedReasonOf,
  runCrateTest,
} from './ci-push-checks-rust-tests-task.ts';
import { systemLibrariesFor, } from './ci-push-checks-system-libraries.ts';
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

/**
 How many bytes one mebibyte holds.
 */
const BYTES_PER_MEBIBYTE = 1_048_576;

/**
 The folder under a crate that Cargo builds into.
 */
const BUILD_FOLDER = 'target';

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

/**
 Removes what one crate's tests built, after saying how much disk it took.
 */
export type CrateBuildRemover = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly print: (line: string,) => void;
},) => Promise<void>;

/**
 Says how much disk one crate's build folder holds and how much the disk has left, and removes the build folder when this
 is a runner. A developer's build folder is never removed.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param print - where the step's lines go

 @param onRunner - whether this is a GitHub runner, where alone the folder is removed

 @example
 ```ts
 await removeCrateBuild({ folder: 'package/a/core-rust', cwd: process.cwd(), print: say });
 ```
 */
export async function removeCrateBuild({
  folder,
  cwd,
  print,
  onRunner = process.env
    .GITHUB_ACTIONS
    === 'true',
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly print: (line: string,) => void;
  readonly onRunner?: boolean;
},): Promise<void> {
  /**
   The crate's build folder.
   */
  const build = join(
    cwd,
    folder,
    BUILD_FOLDER,
  );
  /**
   What the build folder takes, as `du` counts it.
   */
  const used = await runProgram({
    file: 'du',
    args: [
      '--summarize',
      '--block-size=1M',
      build,
    ],
    cwd,
    captureStdout: true,
    captureStderr: true,
  },);
  /**
   What the disk has left.
   */
  const disk = await statfs(cwd,);
  /**
   The free space in mebibytes.
   */
  const free = Math.floor((disk.bavail * disk.bsize) / BYTES_PER_MEBIBYTE,);
  /**
   The build folder's size as `du` wrote it, before its tab.
   */
  const [size,] = used.stdout
    .split('\t',);
  print(`rust-test-disk ${folder} build-mebibytes=${used.status === 0 ? (size ?? '0') : '0'} free-mebibytes=${String(free,)}`,);
  if (!onRunner) return;
  await rm(
    build,
    {
      recursive: true,
      force: true,
    },
  );
}

//endregion What a run reads and does

//region Testing the crates of one shard

/**
 What one crate's fetch and tests left.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param fetch - fetches the crate's dependencies

 @param runTest - runs its test task

 @param print - where the step's lines go

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOfCrate({ folder: 'package/a/core-rust', cwd: process.cwd(), fetch: fetchCrate, runTest: runCrateTest, print: say });
 ```
 */
async function outcomeOfCrate({
  folder,
  cwd,
  fetch,
  runTest,
  print,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly fetch: CrateFetcher;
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

 @param runTest - runs one crate's test task

 @param removeBuild - removes what a crate's tests built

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
  runTest = runCrateTest,
  removeBuild = removeCrateBuild,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly fetch?: CrateFetcher;
  readonly runTest?: CrateTestRunner;
  readonly removeBuild?: CrateBuildRemover;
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
    await removeBuild({
      folder,
      cwd,
      print,
    },);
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
