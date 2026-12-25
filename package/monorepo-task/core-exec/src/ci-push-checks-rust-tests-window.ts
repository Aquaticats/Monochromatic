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

import {
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import {
  redReasonOf,
  runNeededStep,
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
import {
  fetchCrate,
  type CrateFetcher,
  type NeededStepRunner,
} from './ci-push-checks-rust-tests-run.ts';
import {
  CRATE_WINDOW_TEST_TARGET_NAME,
  WINDOW_COMPOSITOR_CRATE,
} from './ci-push-checks-rust-tests-other-checks.ts';
import {
  crateFailingLinesOf,
  crateRedReasonOf,
} from './ci-push-checks-rust-tests-task.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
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
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The task that builds the compositor, which every window test starts.
 */
export const WINDOW_COMPOSITOR_BUILD_TASK: string = `//${WINDOW_COMPOSITOR_CRATE}:build`;

/**
 Where the built compositor lies under the checkout.
 */
const COMPOSITOR_PROGRAM = `${WINDOW_COMPOSITOR_CRATE}/target/release/monochromatic-nested-wayland-session`;

/**
 Where a window test that failed leaves what a person needs to see why, from the checkout root. The job uploads this
 folder of a red run.
 */
export const WINDOW_EVIDENCE_FOLDER = 'target/window-test-evidence';

/**
 Where the tests themselves write their program's log and a picture of its window, one folder for each test that failed.
 The starting library (`package/nested-wayland-session/starting-a-program-in-a-test-rust`) and the boundary tests name
 the same place. A green crate's leftovers, such as those of a test that expects a failure, are removed.
 */
export const WINDOW_EVIDENCE_OF_TESTS_FOLDER: string = `${WINDOW_EVIDENCE_FOLDER}/from-the-tests`;

//endregion Constants

//region What a window test run answers

/**
 What became of one crate's window test.
 */
export type CrateWindowOutcome = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   The task that ran, which runs it again.
   */
  readonly task: string;
  /**
   Whether the window test passed, failed, or was not started.
   */
  readonly verdict: PackageTestOutcome['verdict'];
  /**
   Why it is red, or an empty string for a pass.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   How long it took, in milliseconds.
   */
  readonly milliseconds: number;
};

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
 Keeps what one red window test printed and left.
 */
export type CrateWindowKeeper = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly output: string;
},) => Promise<void>;

/**
 Removes what the tests of a green window test left.
 */
export type CrateWindowCleaner = (request: { readonly cwd: string; },) => Promise<void>;

//endregion What a window test run answers

//region What a run reads and does

/**
 The task that tests one crate's window, as its `BUILD` file declares it.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns the task reference, or nothing for a crate that declares no window test

 @example
 ```ts
 await crateWindowTaskIn({ folder: 'package/file-manager/app', cwd: process.cwd() });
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
 await runWindowTask({ task: '//package/file-manager/app:test.wayland', cwd: process.cwd() });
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
  },);
}

/**
 Removes what tests left in their evidence folder.

 @param cwd - the checkout root

 @example
 ```ts
 await clearTestEvidence({ cwd: process.cwd() });
 ```
 */
export async function clearTestEvidence({ cwd, }: { readonly cwd: string; },): Promise<void> {
  await rm(
    join(
      cwd,
      WINDOW_EVIDENCE_OF_TESTS_FOLDER,
    ),
    {
      force: true,
      recursive: true,
    },
  );
}

/**
 Keeps the output of a red window test, and what its tests left, in a folder of the crate's own, so the artifact of a red
 run names them.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param output - everything the task printed

 @example
 ```ts
 await keepWindowEvidence({ folder: 'package/file-manager/app', cwd: process.cwd(), output: 'log' });
 ```
 */
export async function keepWindowEvidence({
  folder,
  cwd,
  output,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly output: string;
},): Promise<void> {
  /**
   The folder of this crate's evidence, one flat name for each crate.
   */
  const evidence = join(
    cwd,
    WINDOW_EVIDENCE_FOLDER,
    folder.replaceAll(
      '/',
      '_',
    ),
  );
  await mkdir(
    evidence,
    { recursive: true, },
  );
  await writeFile(
    join(
      evidence,
      'task-output.log',
    ),
    output,
  );
  try {
    await rename(
      join(
        cwd,
        WINDOW_EVIDENCE_OF_TESTS_FOLDER,
      ),
      join(
        evidence,
        'from-the-tests',
      ),
    );
  }
  catch (error) {
    // A test that failed before its session had a folder, or a build that failed, leaves nothing to move.
    if ((!(error instanceof Error)) || (!('code' in error)) || (error.code !== 'ENOENT')) throw error;
  }
}

/**
 Says which driver the window tests draw with, in the compositor's own words.

 @param cwd - the checkout root

 @returns the lines the compositor answered

 @example
 ```ts
 await drawingLinesOf({ cwd: process.cwd() });
 ```
 */
export async function drawingLinesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly string[]> {
  /**
   What the compositor lists of this runner.
   */
  const listed = await runProgram({
    file: join(
      cwd,
      COMPOSITOR_PROGRAM,
    ),
    args: ['--list-gpus',],
    cwd,
    captureStdout: true,
  },);
  return [
    `Window tests draw on the processor, a hosted runner has no graphics card. The compositor's --list-gpus ended with status ${String(listed.status,)}:`,
    ...listed.stdout
      .trimEnd()
      .split('\n',)
      .map(function indented(line: string,): string {
        return `    ${line}`;
      },),
  ];
}

//endregion What a run reads and does

//region The compositor every window test starts

/**
 Why the compositor cannot be used, or an empty string when it is built. Its locked dependencies are fetched first, as
 each crate's are.

 @param cwd - the checkout root

 @param fetch - fetches one crate's dependencies

 @param runNeeded - meets one step

 @returns the reason, or an empty string

 @example
 ```ts
 await compositorFailureOf({ cwd: process.cwd(), fetch, runNeeded });
 ```
 */
async function compositorFailureOf({
  cwd,
  fetch,
  runNeeded,
}: {
  readonly cwd: string;
  readonly fetch: CrateFetcher;
  readonly runNeeded: NeededStepRunner;
},): Promise<string> {
  /**
   What fetching the compositor's locked dependencies left.
   */
  const fetched = await fetch({
    folder: WINDOW_COMPOSITOR_CRATE,
    cwd,
  },);
  if (fetched.status !== 0) {
    return `the locked dependencies of the nested compositor could not be fetched: cargo ended with exit status ${String(fetched.status,)}`;
  }
  /**
   What building it left.
   */
  const built = await runNeeded({
    step: {
      kind: 'task',
      target: WINDOW_COMPOSITOR_BUILD_TASK,
    },
    cwd,
  },);
  /**
   Why the build is red, or an empty string.
   */
  const reason = redReasonOf({ run: built, },);
  return reason === '' ? '' : `the nested compositor could not be built: ${reason}`;
}

//endregion The compositor every window test starts

//region The window tests of one shard

/**
 Why one window test run is red, in words that name it, or an empty string when it passed. A run is green only when a
 test ran, as for the crate's other tests.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 windowRedReasonOf({ run: { status: 0, output: '' } });
 ```
 */
export function windowRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  return crateRedReasonOf({ run, },)
    .replaceAll(
      'test task',
      `${CRATE_WINDOW_TEST_TARGET_NAME} task`,
    );
}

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

 @param keep - keeps a red test's output and what its tests left

 @param clear - removes what the tests of a green one left

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each window test

 @example
 ```ts
 await testCrateWindows({ folders: ['package/file-manager/app'], outcomes, cwd: process.cwd() });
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
   Why no window test can run, or an empty string.
   */
  const unusable = await compositorFailureOf({
    cwd,
    fetch,
    runNeeded,
  },);
  if (unusable === '') {
    for (const line of await drawing({ cwd, },)) print(line,);
  }
  print('::endgroup::',);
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
    print(`rust-window-test-time ${folder} ${String(milliseconds,)}`,);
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

/**
 Each crate's outcome with its window test in it: red when either is red, and the task that runs each red one again.

 @param outcomes - what became of each crate's tests

 @param windows - what became of each window test

 @returns each crate's outcome

 @example
 ```ts
 withWindowOutcomes({ outcomes: [], windows: [] });
 ```
 */
export function withWindowOutcomes({
  outcomes,
  windows,
}: {
  readonly outcomes: readonly PackageTestOutcome[];
  readonly windows: readonly CrateWindowOutcome[];
},): readonly PackageTestOutcome[] {
  /**
   Each window test by its crate.
   */
  const windowOf = new Map(windows.map(function byFolder(window: CrateWindowOutcome,): readonly [
    string,
    CrateWindowOutcome,
  ] {
    return [
      window.folder,
      window,
    ];
  },),);
  return outcomes.map(function withWindow(outcome: PackageTestOutcome,): PackageTestOutcome {
    /**
     The crate's window test, when it has one.
     */
    const window = windowOf.get(outcome.folder,);
    if (window === undefined) return outcome;
    /**
     The two times together.
     */
    const milliseconds = outcome.milliseconds + window.milliseconds;
    if (window.verdict === 'passed') return {
      ...outcome,
      milliseconds,
    };
    /**
     Both reasons, the crate's tests' first.
     */
    const reason = [
      outcome.reason,
      window.reason,
    ]
      .filter(function isSaid(words: string,): boolean {
        return words !== '';
      },)
      .join('; ',);
    return {
      folder: outcome.folder,
      verdict: (outcome.verdict === 'passed') && (window.verdict === 'not-looked-at') ? 'not-looked-at' : 'failed',
      reason,
      failingLines: [
        ...outcome.failingLines,
        ...window.failingLines,
      ],
      redTasks: [
        ...outcome.redTasks,
        window.task,
      ],
      milliseconds,
    };
  },);
}

//endregion The window tests of one shard
