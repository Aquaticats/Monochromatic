/**
 What one shard of the package tests check tests with: the steps packages need run once, the tasks that build, type check
 and test them, and the files a part of a package runs.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  buildingOnce,
  ownBuildsOf,
  testsRunEveryBuild,
  unitTestBuildFoldersOf,
  type OwnBuilds,
  type OwnBuildTarget,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import { CONTAINER_TEST_EXEMPTIONS, } from './ci-push-checks-container-tests.data.ts';
import { containerTestTaskNamesOf, } from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_TASK_EXEMPTIONS, } from './ci-push-checks-fuzz.data.ts';
import { fuzzTaskNamesOf, } from './ci-push-checks-fuzz-targets.ts';
import type {
  OxlintProgramAnswer,
  OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import {
  packageTasksOf,
  type PackageTasks,
} from './ci-push-checks-package-tests-targets.ts';
import { longestFirstFilesOf, } from './ci-push-checks-package-test-file-times.ts';
import type { PackageTestFilesRunner, } from './ci-push-checks-package-test-files-run.ts';
import type {
  NeededStepRunner,
  PackageTargetsReader,
  ShardTools,
} from './ci-push-checks-package-tests-one-package.ts';
import {
  environmentNeededBy,
  stepsNeededBy,
  toolsNeededBy,
  type NeededStep,
  type PackageOwnBuild,
  type PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type {
  PackageTaskRunner,
  PackageTasksRunner,
} from './ci-push-checks-package-tests-other-task.ts';
import type {
  OutputWriter,
  PackageTestRun,
  PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
import { OTHER_CHECKS_TASKS, } from './ci-push-checks-plan-package-inputs.ts';

//region What a shard tests with

/**
 What one shard's tools are made from.
 */
export type ShardToolsOptions = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads the moment, in milliseconds since the epoch.
   */
  readonly now: () => number;
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one package.
   */
  readonly runBuild: OxlintTaskRunner;
  /**
   Reads what a package's `BUILD` file declares.
   */
  readonly targetsOf: PackageTargetsReader;
  /**
   What packages need before their tests.
   */
  readonly needs: readonly PackageRunnerNeed[];
  /**
   The packages not built by their own `build` target.
   */
  readonly ownBuilds: readonly PackageOwnBuild[];
  /**
   Runs one task, or pulls one image, a package needs.
   */
  readonly runNeeded: NeededStepRunner;
  /**
   The Pants addresses of the tasks this check leaves alone.
   */
  readonly leftOutAddresses: ReadonlySet<string>;
  /**
   Runs one package's type check task.
   */
  readonly runTypeCheck: NeededStepRunner;
  /**
   Runs one package's unit test task.
   */
  readonly runTest: PackageTestRunner;
  /**
   Runs one part of a package's unit test files.
   */
  readonly runTestFiles: PackageTestFilesRunner;
  /**
   Runs one package's window test task.
   */
  readonly runWindowTest: NeededStepRunner;
  /**
   Runs one of a package's other test tasks.
   */
  readonly runTestTask: PackageTaskRunner;
  /**
   Runs several of a package's other test or lint tasks together in one Pants call.
   */
  readonly runTestTasks: PackageTasksRunner;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
};

/**
 The tools one shard tests its work items with.

 @param options - what the shard runs its packages and parts with

 @returns the tools

 @example
 ```ts
 shardToolsOf({ cwd: process.cwd(), now: Date.now, needsOf: oxlintBuildNeeds, runBuild: runBuildTask, targetsOf: packageTargetsOf, needs: PACKAGE_TEST_RUNNER_NEEDS, ownBuilds: PACKAGE_TEST_OWN_BUILDS, runNeeded: runNeededStep, leftOutAddresses: new Set(), runTypeCheck: runNeededStep, runTest: runPackageTest, runTestFiles: runPackageTestFiles, runWindowTest: runNeededStep, runTestTask: runPackageTask, runTestTasks: runPackageTasks, print: say });
 ```
 */
export function shardToolsOf(options: ShardToolsOptions,): ShardTools {
  /**
   What the shard runs its packages and parts with.
   */
  const {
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
  } = options;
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
  return {
    cwd,
    needsOf,
    runTest: async function testing({
      folder,
      cwd: root,
      write,
    }: {
      readonly folder: string;
      readonly cwd: string;
      readonly write?: OutputWriter;
    },): Promise<PackageTestRun> {
      return await runTest({
        folder,
        cwd: root,
        environment: environmentNeededBy({
          folder,
          needs,
        },),
        ...(write === undefined ? {} : { write, }),
      },);
    },
    now,
    print,
    runTestTask: async function runningTestTask({
      folder,
      task,
      write,
    }: {
      readonly folder: string;
      readonly task: string;
      readonly write?: OutputWriter;
    },): Promise<PackageTestRun> {
      return await runTestTask({
        task,
        cwd,
        environment: environmentNeededBy({
          folder,
          needs,
        },),
        ...(write === undefined ? {} : { write, }),
      },);
    },
    runTestTasks: async function runningTestTasks({
      folder,
      tasks,
      write,
    }: {
      readonly folder: string;
      readonly tasks: readonly string[];
      readonly cwd: string;
      readonly write?: OutputWriter;
    },): Promise<PackageTestRun> {
      return await runTestTasks({
        tasks,
        cwd,
        environment: environmentNeededBy({
          folder,
          needs,
        },),
        ...(write === undefined ? {} : { write, }),
      },);
    },
    runTestFiles: async function runningTestFiles({
      folder,
      files,
      write,
    }: {
      readonly folder: string;
      readonly files: readonly string[];
      readonly cwd: string;
      readonly write?: OutputWriter;
    },): Promise<PackageTestRun> {
      return await runTestFiles({
        folder,
        files: longestFirstFilesOf({
          folder,
          files,
        },),
        cwd,
        environment: environmentNeededBy({
          folder,
          needs,
        },),
        ...(write === undefined ? {} : { write, }),
      },);
    },
    unitTestBuildFoldersOf: async function unitTestBuildsOf(folder: string,): Promise<readonly string[]> {
      /**
       The package's targets.
       */
      const targets = await targetsOf({
        folder,
        cwd,
      },);
      return unitTestBuildFoldersOf({
        folder,
        targets,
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
        tools: [...toolsNeededBy({
          folder,
          needs,
        },),],
      },);
    },
    runTypeCheck: async function typeChecking(
      task: string,
      write?: OutputWriter,
    ): Promise<PackageTestRun> {
      return await runTypeCheck({
        step: {
          kind: 'task',
          target: task,
        },
        cwd,
        ...(write === undefined ? {} : { write, }),
      },);
    },
    runWindowTest: async function windowTesting(
      task: string,
      write?: OutputWriter,
    ): Promise<PackageTestRun> {
      return await runWindowTest({
        step: {
          kind: 'task',
          target: task,
        },
        cwd,
        ...(write === undefined ? {} : { write, }),
      },);
    },
    build: async function buildImported(
      folder: string,
      useFullBuild?: boolean,
    ): Promise<OxlintProgramAnswer> {
      return await buildOnce({
        folder,
        ...(useFullBuild === undefined ? {} : { useFullBuild, }),
      },);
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
    runNeeded: function runOnce(
      step: NeededStep,
      write?: OutputWriter,
    ): Promise<PackageTestRun> {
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
        ...(write === undefined ? {} : { write, }),
      },);
      neededRuns.set(
        key,
        ran,
      );
      return ran;
    },
  };
}

//endregion What a shard tests with
