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
  packageOutputWriters,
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
import { TESTED_PACKAGE_MILLISECONDS, } from './ci-push-checks-tested-package-times.data.ts';
import {
  PACKAGE_TEST_OWN_BUILDS,
  PACKAGE_TEST_RUNNER_NEEDS,
} from './ci-push-checks-tested-package-runner-needs.data.ts';
import { OTHER_CHECKS_TASKS, } from './ci-push-checks-chooser-package-inputs.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import * as measuredTime from './ci-push-checks-measured-time.ts';
import {
  readTimeJudgingTestPackagesOf,
  type TimeJudgingTestPackagesRead,
} from './ci-push-checks-package-tests-time-judging-packages.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

export type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Measured package time from which a package runs alone, one after another.

 Measured on 2026-12-31 at GitHub over 39 packages (runs 52905120792 to 52908492488): `package/pi-shared/subagent-driver`
 took 261 s alone and 356 s beside others, `package/music-player/design` 72 and 126 s,
 `package/test-harness/core-expect` 42 and 72 s, `package/pi-plugin/rate-limit-fallback` 32 and 62 s, while the 32
 packages under 30 s add up to 301 s of 888 s and took one to two times as long beside others.
 */
export const PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS: number = 30_000;

/**
 Time beside other packages from which a small package counts as grown: twice the border, about what running beside others
 cost at most in the same measurement.
 */
const GROWN_PACKAGE_MILLISECONDS = 2 * PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS;

/**
 Memory one package reserves for Pants, its build and its tests, and memory kept for the runner, Node and Pants beside
 the packages: the shares the trial of 2026-12-30 used (`ffb69ee6983`).
 */
const PACKAGE_TESTS_MEMORY_PER_PACKAGE_BYTES = 2_147_483_648;
/**
 Memory kept for the runner, Node and Pants beside the packages.
 */
const PACKAGE_TESTS_RUNNER_MEMORY_BYTES = 2_147_483_648;

//endregion Constants

//region The pool and the package groups

/**
 Whether a package's measured time puts it over the border, so it runs alone; a package with no measured time counts as
 big.

 @param folder - the package folder

 @returns whether it runs alone

 @example
 ```ts
 runsAloneMeasuredOf('package/pi-shared/subagent-driver'); // true
 ```
 */
function runsAloneMeasuredOf(folder: string,): boolean {
  /**
   The package's measured time, absent when no run has measured it.
   */
  const milliseconds = TESTED_PACKAGE_MILLISECONDS.get(folder,);
  return (milliseconds === undefined) || (milliseconds >= PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS);
}

//endregion The pool and the package groups

//region Testing the packages of one shard

/**
 Builds, type checks and tests each package of one shard, one after another.

 @param folders - the shard's package folders, in the order they run

 @param works - the shard's work items, a whole package or one part of it, or nothing to run each folder whole

 @param cwd - the checkout root

 @param deadline - the moment after which no further package starts, in milliseconds since the epoch

 @param now - reads the moment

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

 @param timeJudgingTestPackagesOf - reads the packages whose unit tests judge time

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
  timeJudgingTestPackagesOf = readTimeJudgingTestPackagesOf,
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
  readonly reportMeasuredTime?: typeof measuredTime.reportMeasuredTime;
  readonly timeJudgingTestPackagesOf?: (cwd: string,) => Promise<TimeJudgingTestPackagesRead>;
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
   Runs one work item and says what became of it.

   @param work - the package or part

   @param measuredAlone - whether no package ran beside it

   @returns what became of it
   */
  async function runOneWork({
    work,
    measuredAlone,
  }: {
    readonly work: PackageTestWork;
    readonly measuredAlone: boolean;
  },): Promise<PackageTestOutcome> {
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
    if (now() >= deadline) {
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
     When this work item started.
     */
    const startedAt = now();
    /**
     The title of this package's group.
     */
    const title = `${folder}${partLabel} (${String(shardWorks.indexOf(work,) + 1,)} of ${String(shardWorks.length,)})`;
    /**
     This package's output, buffered until its run ends.
     */
    const chunks: string[] = [];
    /**
     Appends raw output text to this package's buffer.

     @param text - the raw output text
     */
    function write(text: string,): void {
      chunks.push(text,);
    }
    /**
     Appends one line to this package's buffer.

     @param line - the line's text
     */
    function printLine(line: string,): void {
      chunks.push(`${line}\n`,);
    }
    /**
     Prints this package's one group, after its run ended.
     */
    function flush(): void {
      /**
       This package's output text.
       */
      const text = chunks.join('',);
      /**
       This package's lines.
       */
      const lines = text.split('\n',);
      if (lines.at(-1,) === '') lines.pop();
      print(`::group::${title}`,);
      for (const line of lines) print(line,);
      print('::endgroup::',);
    }
    /**
     What this package runs with, its output kept in its own group.
     */
    const itemTools: ShardTools = {
      ...tools,
      print: printLine,
      write,
    };
    if (split) printLine(`part-files ${workKeyOf(work,)} ${work.files
      .join(' ',)}`,);
    if (work.selection === undefined) {
      printLine(`unit test files ${folder}${partLabel}: running all ${String(work.files.length,)} active unit test files, leaving out 0`,);
    }
    else if (work.selection.all) {
      printLine(`unit test files ${folder}${partLabel}: running all ${String(work.files.length,)} active unit test files, leaving out 0 -- ${work.selection.reason}; files: ${work.files.join(' ',)}`,);
    }
    else {
      printLine(`unit test files ${folder}${partLabel}: running ${String(work.files.length,)} of ${String(work.selection.total,)} active unit test files, leaving out ${String(work.selection.omitted,)} -- ${work.selection.reason}`,);
      /**
       The reason of each selected file of the package, by its relative path.
       */
      const reasons = new Map(work.selection.files
        .map(function entryOf(entry): readonly [string, string] {
          return [entry.file, entry.reason,] as const;
        },),);
      for (const file of work.files) printLine(`    runs ${file} -- ${reasons.get(file,) ?? work.selection.reason}`,);
    }
    /**
     What became of the package or part.
     */
    const outcome = await packageOutputWriters.run(
      write,
      function runPackage() {
        return outcomeOf({
          folder,
          tools: itemTools,
          work,
        },);
      },
    );
    flush();
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    /**
     The time in seconds, for the run's line.
     */
    const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
    if (split) {
      for (const warning of [measuredTime.farLongerThanListedWarning({
        item: `${folder}${partLabel}`,
        listedMilliseconds: work.milliseconds,
        measuredMilliseconds: milliseconds,
      },),]) {
        if (warning !== '') printError(warning,);
      }
    }
    // A small package that has grown is found out here: its next run is alone and gives the table its proper time.
    else if (measuredAlone || (milliseconds >= GROWN_PACKAGE_MILLISECONDS)) {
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
  }
  /**
   The packages whose unit test files use a time-judging helper.
   */
  const timeJudging = await timeJudgingTestPackagesOf(cwd,);
  if ((typeof timeJudging) === 'symbol') print('the packages whose unit tests judge time could not be read; every package runs alone',);
  /**
   Whether a package must run alone.

   @param folder - the package folder

   @returns whether it must run alone
   */
  function runsAlone(folder: string,): boolean {
    if ((typeof timeJudging) === 'symbol') return true;
    return runsAloneMeasuredOf(folder,) || timeJudging.includes(folder,);
  }
  /**
   The packages that run alone.
   */
  const bigWorks = shardWorks.filter(function isBig(work: PackageTestWork,) {
    return runsAlone(work.folder,);
  },);
  /**
   The packages under the border, which run beside each other.
   */
  const smallWorks = shardWorks.filter(function isSmall(work: PackageTestWork,) {
    return !runsAlone(work.folder,);
  },);
  /**
   The memory left for packages beside the runner's own share.
   */
  const memoryForPackages = totalMemoryBytes - PACKAGE_TESTS_RUNNER_MEMORY_BYTES;
  /**
   Packages the memory can hold.
   */
  const byMemory = Math.floor((memoryForPackages > 0 ? memoryForPackages / PACKAGE_TESTS_MEMORY_PER_PACKAGE_BYTES : 0),);
  /**
   At least one package, however little memory is left.
   */
  const atLeastOne = Math.max(
    1,
    byMemory,
  );
  /**
   How many small packages run at once on this machine.
   */
  const atOnce = Math.min(
    processors,
    atLeastOne,
  );
  /**
   What became of each package or part, big ones first.
   */
  const outcomes: PackageTestOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- big packages' test files fill the four processors, so they run one after another. */
  for (const work of bigWorks) {
    outcomes.push(await runOneWork({
      work,
      measuredAlone: true,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  outcomes.push(...await runInBoundedPool({
    items: smallWorks,
    atOnce,
    run: async function runSmall(work: PackageTestWork,): Promise<PackageTestOutcome> {
      return await runOneWork({
        work,
        measuredAlone: (smallWorks.length <= 1) || (atOnce === 1),
      },);
    },
  },),);
  return outcomes;
}
