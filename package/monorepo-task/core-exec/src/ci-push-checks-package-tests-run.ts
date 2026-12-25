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

import { oxlintBuildNeeds, } from './ci-push-checks-oxlint-build-needs.ts';
import {
  runBuildTask,
  type OxlintProgramAnswer,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import {
  buildingOnce,
  ownBuildsOf,
  testsRunEveryBuild,
  type OwnBuilds,
  type OwnBuildTarget,
  type PackageNeedsReader,
  type PackageOwnBuild,
} from './ci-push-checks-package-tests-builds.ts';
import {
  outcomeOf,
  packageTargetsOf,
  type NeededStepRunner,
  type PackageTargetsReader,
  type PackageTestOutcome,
  type ShardTools,
} from './ci-push-checks-package-tests-one-package.ts';
import {
  environmentNeededBy,
  stepsNeededBy,
  type NeededStep,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import { CONTAINER_TEST_EXEMPTIONS, } from './ci-push-checks-container-tests.data.ts';
import { containerTestTaskNamesOf, } from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_TASK_EXEMPTIONS, } from './ci-push-checks-fuzz.data.ts';
import { fuzzTaskNamesOf, } from './ci-push-checks-fuzz-targets.ts';
import {
  leftOutAddressesOf,
  packageTasksOf,
  type PackageTasks,
} from './ci-push-checks-package-tests-targets.ts';
import {
  runPackageTask,
  type PackageTaskRunner,
} from './ci-push-checks-package-tests-other-task.ts';
import {
  runNeededStep,
  runPackageTest,
  type PackageTestRun,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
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

export type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region Testing the packages of one shard

/**
 Builds, type checks and tests each package of one shard, one after another.

 @param folders - the shard's package folders, in the order they run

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

 @param runWindowTest - runs one package's window test task

 @param runTestTask - runs one of a package's other test tasks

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
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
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
  runWindowTest = runNeededStep,
  runTestTask = runPackageTask,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly needsOf?: PackageNeedsReader;
  readonly runBuild?: OxlintTaskRunner;
  readonly targetsOf?: PackageTargetsReader;
  readonly needs?: readonly PackageRunnerNeed[];
  readonly ownBuilds?: readonly PackageOwnBuild[];
  readonly runNeeded?: NeededStepRunner;
  readonly leftOutAddresses?: ReadonlySet<string>;
  readonly runTypeCheck?: NeededStepRunner;
  readonly runTest?: PackageTestRunner;
  readonly runWindowTest?: NeededStepRunner;
  readonly runTestTask?: PackageTaskRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly PackageTestOutcome[]> {
  /**
   Builds one folder, or answers with what an earlier package's request left.
   */
  const buildOnce = buildingOnce({
    runBuild,
    cwd,
  },);
  /**
   Results of the steps packages need, each done once.
   */
  const neededRuns = new Map<string, Promise<PackageTestRun>>();
  /**
   What this shard tests with.
   */
  const tools: ShardTools = {
    cwd,
    needsOf,
    runTest: async function testing({
      folder,
      cwd: root,
    }: {
      readonly folder: string;
      readonly cwd: string;
    },): Promise<PackageTestRun> {
      return await runTest({
        folder,
        cwd: root,
        environment: environmentNeededBy({
          folder,
          needs,
        },),
      },);
    },
    now,
    print,
    runTestTask: async function runningTestTask({
      folder,
      task,
    }: {
      readonly folder: string;
      readonly task: string;
    },): Promise<PackageTestRun> {
      return await runTestTask({
        task,
        cwd,
        environment: environmentNeededBy({
          folder,
          needs,
        },),
      },);
    },
    checksOf: async function checking(folder: string,): Promise<PackageTasks> {
      /**
       The package's targets.
       */
      const targets = await targetsOf({
        folder,
        cwd,
      },);
      /**
       The tests of its that the container tests job runs, which this job leaves out.
       */
      const containerTaskAddresses = containerTestTaskNamesOf({
        folder,
        targets,
        otherChecksTasks: OTHER_CHECKS_TASKS,
        exemptions: CONTAINER_TEST_EXEMPTIONS,
      },)
        .map(function addressOfTask(name: string,): string {
          return `//${folder}:${name}`;
        },);
      /**
       The tests of its that the fuzz job runs, which this job leaves out.
       */
      const fuzzTaskAddresses = fuzzTaskNamesOf({
        folder,
        targets,
        otherChecksTasks: OTHER_CHECKS_TASKS,
        exemptions: FUZZ_TASK_EXEMPTIONS,
      },)
        .map(function addressOfTask(name: string,): string {
          return `//${folder}:${name}`;
        },);
      return packageTasksOf({
        folder,
        targets,
        leftOutAddresses: new Set([
          ...leftOutAddresses,
          ...containerTaskAddresses,
          ...fuzzTaskAddresses,
        ],),
      },);
    },
    runTypeCheck: async function typeChecking(task: string,): Promise<PackageTestRun> {
      return await runTypeCheck({
        step: {
          kind: 'task',
          target: task,
        },
        cwd,
      },);
    },
    runWindowTest: async function windowTesting(task: string,): Promise<PackageTestRun> {
      return await runWindowTest({
        step: {
          kind: 'task',
          target: task,
        },
        cwd,
      },);
    },
    build: async function buildImported(folder: string,): Promise<OxlintProgramAnswer> {
      return await buildOnce({ folder, },);
    },
    ownBuildsOf: async function ownBuilding(folder: string,): Promise<OwnBuilds> {
      /**
       What the package's `BUILD` file declares.
       */
      const targets = await targetsOf({
        folder,
        cwd,
      },);
      /**
       The builds its tests need.
       */
      const builds = ownBuildsOf({
        folder,
        targets,
        exceptions: ownBuilds,
      },);
      return {
        testsRunThem: testsRunEveryBuild({
          targets,
          builds,
        },),
        builds: builds.map(function building(target: OwnBuildTarget,) {
          return async function build(): Promise<OxlintProgramAnswer> {
            return await buildOnce({
              folder,
              useFullBuild: target === 'build',
            },);
          };
        },),
      };
    },
    stepsOf: function stepsOf(folder: string,): readonly NeededStep[] {
      return stepsNeededBy({
        folder,
        needs,
      },);
    },
    runNeeded: function runOnce(step: NeededStep,): Promise<PackageTestRun> {
      /**
       What names this step among the run's steps.
       */
      const key = `${step.kind} ${step.target}`;
      /**
       The run an earlier package already asked for.
       */
      const held = neededRuns.get(key,);
      if (held !== undefined) return held;
      /**
       This run.
       */
      const ran = runNeeded({
        step,
        cwd,
      },);
      neededRuns.set(
        key,
        ran,
      );
      return ran;
    },
  };
  /**
   What became of each package.
   */
  const outcomes: PackageTestOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the packages share the checkout's build outputs, so they are tested one after another. */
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
    const outcome = await outcomeOf({
      folder,
      tools,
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
    print(`package-time ${folder} ${String(milliseconds,)}`,);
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

/**
 The run's last lines: how many packages passed, and each red one with why and the lines that say what failed.

 @param outcomes - what became of each package

 @returns the lines

 @example
 ```ts
 summaryLinesOf({ outcomes: [] }); // ['0 package(s) passed, 0 red']
 ```
 */
export function summaryLinesOf({ outcomes, }: { readonly outcomes: readonly PackageTestOutcome[]; },): readonly string[] {
  /**
   The packages that are red.
   */
  const red = outcomes.filter(function isRed(outcome: PackageTestOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    `${String(outcomes.length - red.length,)} package(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf(outcome: PackageTestOutcome,): readonly string[] {
      return [
        `red ${outcome.folder}: ${outcome.reason}`,
        ...outcome.failingLines
          .map(function indented(line: string,): string {
            return `    ${line}`;
          },),
      ];
    },),
  ];
}

//endregion Testing the packages of one shard
