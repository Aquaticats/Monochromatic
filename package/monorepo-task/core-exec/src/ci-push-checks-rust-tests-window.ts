/**
 The window tests of the Rust tests check: a crate whose `BUILD` file declares a `test.wayland` target starts its built
 program in the nested compositor (`package/nested-wayland-session/cli`), after every crate of the shard has run its
 tests.

 They run after, in the same job, so that a program built for its tests is not built again on another runner, and no crate
 waits for the compositor's build before its tests start. A hosted runner has no graphics card: the compositor draws with
 Mesa's software rasterizer and says so in the job's log. A window test that cannot start its session fails; nothing
 here skips one.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
import {
  runNeededStep,
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  CRATE_WINDOW_TEST_TARGET_NAME,
  WINDOW_COMPOSITOR_CRATE,
} from './ci-push-checks-rust-tests-other-checks.ts';
import type { NeededStepRunner, } from './ci-push-checks-needed-steps-met-once.ts';
import {
  fetchCrate,
  type CrateFetcher,
} from './ci-push-checks-rust-tests-run.ts';
import {
  crateFailingLinesOf,
  crateTestEnvironmentOf,
} from './ci-push-checks-rust-tests-task.ts';
import {
  cachedCompositorVerdictOf,
  compositorFailureOf,
  drawingLinesOf,
  type CachedCompositorVerdict,
  type CompositorPreparation,
} from './ci-push-checks-rust-tests-window-compositor.ts';
import {
  clearTestEvidence,
  keepWindowEvidence,
  type CrateWindowCleaner,
  type CrateWindowKeeper,
} from './ci-push-checks-rust-tests-window-evidence.ts';
import {
  windowRedReasonOf,
  type CrateWindowOutcome,
} from './ci-push-checks-rust-tests-window-outcomes.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region What a run reads and does

/**
 Finds the task that tests one crate's window, or nothing.
 */
export type CrateWindowTaskFinder = (request: {
  readonly folder: string;
  readonly cwd: string;
},) => Promise<Absence<string>>;

/**
 Runs one window test task.
 */
export type CrateWindowRunner = (request: {
  readonly task: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 The task that tests one crate's window, as its `BUILD` file declares it.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns the task reference, or nothing for a crate that declares no window test

 @example
 ```ts
 await crateWindowTaskIn({ folder: 'package/system-monitor/app', cwd: process.cwd() });
 ```
 */
export async function crateWindowTaskIn({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<Absence<string>> {
  /**
   The targets of the crate's `BUILD` file.
   */
  const targets = targetsIn(await readFile(
    join(
      cwd,
      folder,
      'BUILD',
    ),
    'utf8',
  ),);
  return targets.has(CRATE_WINDOW_TEST_TARGET_NAME,)
    ? present(`//${folder}:${CRATE_WINDOW_TEST_TARGET_NAME}`,)
    : NOTHING_FOUND;
}

/**
 Runs one window test task through Pants.

 @param task - the task reference

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runWindowTask({ task: '//package/system-monitor/app:test.wayland', cwd: process.cwd() });
 ```
 */
async function runWindowTask({
  task,
  cwd,
}: {
  readonly task: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task, },),
    cwd,
    environment: crateTestEnvironmentOf({ cwd, },),
  },);
}

//endregion What a run reads and does

//region The window tests of one shard

/**
 Tests the window of each crate of a shard that declares a window test, one after another. A crate whose tests were never
 started is left to its own `not-looked-at`.

 @param folders - the shard's crate folders, in the order they ran

 @param outcomes - what became of each crate's tests

 @param cwd - the checkout root

 @param deadline - the moment after which no further window test starts, in milliseconds since the epoch

 @param now - reads the moment

 @param windowTaskIn - finds a crate's window test task

 @param fetch - fetches one crate's dependencies

 @param runNeeded - meets one step, the compositor's build

 @param runWindow - runs a window test task

 @param drawing - says which driver draws

 @param verifyCompositor - checks a compositor build restored from the cache

 @param noteCompositor - receives whether a fresh or cached compositor is there

 @param keep - keeps a red test's output and what its tests left

 @param clear - removes what the tests of a green one left

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each window test

 @example
 ```ts
 await testCrateWindows({ folders: ['package/system-monitor/app'], outcomes, cwd: process.cwd() });
 ```
 */
export async function testCrateWindows({
  folders,
  outcomes,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  windowTaskIn = crateWindowTaskIn,
  fetch = fetchCrate,
  runNeeded = runNeededStep,
  runWindow = runWindowTask,
  drawing = drawingLinesOf,
  verifyCompositor = cachedCompositorVerdictOf,
  noteCompositor,
  keep = keepWindowEvidence,
  clear = clearTestEvidence,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly outcomes: readonly Pick<PackageTestOutcome, 'folder' | 'verdict'>[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly windowTaskIn?: CrateWindowTaskFinder;
  readonly fetch?: CrateFetcher;
  readonly runNeeded?: NeededStepRunner;
  readonly runWindow?: CrateWindowRunner;
  readonly drawing?: typeof drawingLinesOf;
  readonly verifyCompositor?: (request: { readonly cwd: string; },) => Promise<CachedCompositorVerdict>;
  readonly noteCompositor?: (preparation: CompositorPreparation,) => void;
  readonly keep?: CrateWindowKeeper;
  readonly clear?: CrateWindowCleaner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly CrateWindowOutcome[]> {
  /**
   The crates whose tests were never started.
   */
  const notStarted = new Set(outcomes
    .filter(function wasNotStarted(outcome,): boolean {
      return outcome.verdict === 'not-looked-at';
    },)
    .map(function folderOfOutcome(outcome,): string {
      return outcome.folder;
    },),);
  /**
   Each crate with a window test, and the task that runs it.
   */
  const wanted: {
    readonly folder: string;
    readonly task: string;
  }[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the files are read one after another, in the shard's order. */
  for (const folder of folders) {
    if (notStarted.has(folder,)) continue;
    /**
     The crate's window test, when it declares one.
     */
    const task = await windowTaskIn({
      folder,
      cwd,
    },);
    if (task.present) wanted.push({
      folder,
      task: task.value,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (wanted.length === 0) return [];
  await clear({ cwd, },);
  print('::group::the nested compositor the window tests start',);
  /**
   What became of the compositor before the window tests run.
   */
  const prepared = await compositorFailureOf({
    cwd,
    fetch,
    runNeeded,
    freshBuild: folders.includes(WINDOW_COMPOSITOR_CRATE,),
    verify: verifyCompositor,
    print,
  },);
  if (noteCompositor !== undefined) noteCompositor(prepared,);
  /**
   Why no window test can run, or an empty string.
   */
  const unusable = prepared.reason;
  print('::endgroup::',);
  // Outside the folded group, so the job's log says without a click which driver the windows are drawn with.
  if (unusable === '') {
    for (const line of await drawing({ cwd, },)) print(line,);
  }
  /**
   What became of each window test.
   */
  const windows: CrateWindowOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tests share the runner's processors, so they run one after another. */
  for (const [at, {
    folder,
    task,
  },] of wanted.entries()) {
    if (now() >= deadline) {
      /**
       Why a window test the leg had no time left for is red.
       */
      const reason = 'the shard\'s time ran out before its window test started';
      printError(`::error::${folder} was not looked at: ${reason}`,);
      windows.push({
        folder,
        task,
        verdict: 'not-looked-at',
        reason,
        failingLines: [],
        milliseconds: 0,
      },);
      continue;
    }
    /**
     When this window test started.
     */
    const startedAt = now();
    print(`::group::${folder}: ${CRATE_WINDOW_TEST_TARGET_NAME} (${String(at + 1,)} of ${String(wanted.length,)})`,);
    /**
     What the run left, when there is a compositor to run it in.
     */
    const run = unusable === ''
      ? await runWindow({
        task,
        cwd,
      },)
      : {
        status: 1,
        output: unusable,
      };
    print('::endgroup::',);
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    /**
     Why the run is red, or nothing.
     */
    const reason = unusable === '' ? windowRedReasonOf({ run, },) : unusable;
    /**
     The time in seconds, for the run's line.
     */
    const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
    if (reason === '') {
      print(`Passed ${task} in ${seconds} s`,);
      await clear({ cwd, },);
    }
    else {
      printError(`::error::${folder} is red: ${reason} (after ${seconds} s)`,);
      await keep({
        folder,
        cwd,
        output: run.output,
      },);
    }
    windows.push({
      folder,
      task,
      verdict: reason === '' ? 'passed' : 'failed',
      reason,
      failingLines: reason === '' ? [] : crateFailingLinesOf({ output: run.output, },),
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return windows;
}

//endregion The window tests of one shard
