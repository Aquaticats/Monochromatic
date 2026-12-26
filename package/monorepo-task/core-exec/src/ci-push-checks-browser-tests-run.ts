/**
 The browser tests check of `.github/workflows/push-checks.yml`: for each package of a shard, what its suite's pages load
 is built, and its test files run, the browser ones in three browsers and the end-to-end ones in two, one package after
 another.

 A package that is red at the end of a run is named with the tests that failed and carried in the state token, so the
 next push runs it again. A package the run had no time left to start is carried the same way.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  suiteOutcomeOf,
  type SuiteTools,
} from './ci-push-checks-browser-tests-one-package.ts';
import {
  browserSuiteOf,
  runBrowserTests,
  type BrowserSuiteReader,
  type BrowserTestRunner,
} from './ci-push-checks-browser-tests-task.ts';
import { oxlintBuildNeeds, } from './ci-push-checks-oxlint-build-needs.ts';
import {
  runBuildTask,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import {
  buildingOnce,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import {
  packageTargetsOf,
  type NeededStepRunner,
  type PackageTargetsReader,
  type PackageTestOutcome,
} from './ci-push-checks-package-tests-one-package.ts';
import {
  runNeededStep,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  annotationDataOf,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import { farLongerThanListedWarning, } from './ci-push-checks-measured-time-warning.ts';
import {
  BROWSER_SUITE_MILLISECONDS,
  DEFAULT_BROWSER_SUITE_MILLISECONDS,
} from './ci-push-checks-browser-tests-times.data.ts';

//region Constants

/**
 How many of a red package's failed tests its error line names.
 */
const NAMED_TEST_LIMIT = 6;

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region The suites of one shard

/**
 The error line of one red package, which names it and the first tests that failed.

 @param outcome - what became of the package

 @param seconds - how long it took

 @returns the line

 @example
 ```ts
 errorLineOf({ outcome, seconds: '12.3' });
 ```
 */
function errorLineOf({
  outcome,
  seconds,
}: {
  readonly outcome: Omit<PackageTestOutcome, 'milliseconds'>;
  readonly seconds: string;
},): string {
  /**
   The first of the failed tests, when the failing lines name tests.
   */
  const named = outcome.failingLines
    .filter(function isTestName(line: string,): boolean {
      return line.startsWith('[',);
    },);
  /**
   How many more failed than the line names.
   */
  const unnamed = named.length - NAMED_TEST_LIMIT;
  /**
   The tests, in words, or nothing when the failure is no test's.
   */
  const tests = named.length === 0
    ? ''
    : `: ${named.slice(
      0,
      NAMED_TEST_LIMIT,
    )
      .join('; ',)}${unnamed > 0 ? `; and ${String(unnamed,)} more` : ''}`;
  return `::error::${annotationDataOf({ text: `${outcome.folder} is red: ${outcome.reason}${tests} (after ${seconds} s)`, },)}`;
}

/**
 Builds and runs the browser suite of each package of one shard, one after another.

 @param folders - the shard's package folders, in the order they run

 @param cwd - the checkout root

 @param deadline - the moment after which no further package starts, in milliseconds since the epoch

 @param now - reads the moment

 @param suiteOf - reads a package's suite

 @param needsOf - reads what a package's imports need

 @param runBuild - builds one package

 @param targetsOf - reads what a package's `BUILD` file declares

 @param runNeeded - runs one Pants task

 @param runTests - runs a suite's test files

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each package

 @example
 ```ts
 await testBrowserSuites({ folders: ['package/wc/app'], cwd: process.cwd() });
 ```
 */
export async function testBrowserSuites({
  folders,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  suiteOf = browserSuiteOf,
  needsOf = oxlintBuildNeeds,
  runBuild = runBuildTask,
  targetsOf = packageTargetsOf,
  runNeeded = runNeededStep,
  runTests = runBrowserTests,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly suiteOf?: BrowserSuiteReader;
  readonly needsOf?: PackageNeedsReader;
  readonly runBuild?: OxlintTaskRunner;
  readonly targetsOf?: PackageTargetsReader;
  readonly runNeeded?: NeededStepRunner;
  readonly runTests?: BrowserTestRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly PackageTestOutcome[]> {
  /**
   Tasks this run has started, each run once.
   */
  const tasks = new Map<string, Promise<PackageTestRun>>();
  /**
   What this shard runs with.
   */
  const tools: SuiteTools = {
    cwd,
    suiteOf,
    needsOf,
    build: buildingOnce({
      runBuild,
      cwd,
    },),
    targetsOf,
    runTask: function runOnce(task: string,): Promise<PackageTestRun> {
      /**
       The run an earlier package already asked for.
       */
      const held = tasks.get(task,);
      if (held !== undefined) return held;
      /**
       This run.
       */
      const ran = runNeeded({
        step: {
          kind: 'task',
          target: task,
        },
        cwd,
      },);
      tasks.set(
        task,
        ran,
      );
      return ran;
    },
    runTests,
    print,
  };
  /**
   What became of each package.
   */
  const outcomes: PackageTestOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the packages share the checkout's build outputs, so they run one after another. */
  for (const [at, folder,] of folders.entries()) {
    if (now() >= deadline) {
      /**
       Why a package the leg had no time left for is red.
       */
      const reason = 'the shard\'s time ran out before it started';
      printError(`::error::${folder} was not looked at: ${reason}`,);
      outcomes.push({
        folder,
        verdict: 'not-looked-at',
        reason,
        failingLines: [],
        redTasks: [],
        milliseconds: 0,
      },);
      continue;
    }
    /**
     When this package started.
     */
    const startedAt = now();
    print(`::group::${folder} (${String(at + 1,)} of ${String(folders.length,)})`,);
    /**
     What became of the package.
     */
    const outcome = await suiteOutcomeOf({
      folder,
      tools,
    },);
    print('::endgroup::',);
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    /**
     The warning when the suite took far longer than its list said.
     */
    const warning = farLongerThanListedWarning({
      item: folder,
      listedMilliseconds: BROWSER_SUITE_MILLISECONDS.get(folder,) ?? DEFAULT_BROWSER_SUITE_MILLISECONDS,
      measuredMilliseconds: milliseconds,
    },);
    if (warning !== '') printError(warning,);
    /**
     The time in seconds, for the run's line.
     */
    const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
    print(`package-time ${folder} ${String(milliseconds,)}`,);
    if (outcome.verdict === 'passed') print(`Passed ${folder} in ${seconds} s`,);
    else printError(errorLineOf({
      outcome,
      seconds,
    },),);
    outcomes.push({
      ...outcome,
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

//endregion The suites of one shard
