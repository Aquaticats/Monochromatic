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
} from './ci-push-checks-package-tests-builds.ts';
import { CONTAINER_TEST_EXEMPTIONS, } from './ci-push-checks-container-tests.data.ts';
import { containerTestTaskNamesOf, } from './ci-push-checks-container-tests-targets.ts';
import { FUZZ_TASK_EXEMPTIONS, } from './ci-push-checks-fuzz.data.ts';
import { fuzzTaskNamesOf, } from './ci-push-checks-fuzz-targets.ts';
import type { NeededStepRunner, } from './ci-push-checks-needed-steps-met-once.ts';
import type { OxlintProgramAnswer, } from './ci-push-checks-oxlint-program.ts';
import {
  packageTasksOf,
  type PackageTasks,
} from './ci-push-checks-package-tests-targets.ts';
import { longestFirstFilesOf, } from './ci-push-checks-package-test-file-times.ts';
import type { ShardTools, } from './ci-push-checks-package-tests-one-package.ts';
import type { ShardToolsOptions, } from './ci-push-checks-package-tests-shard-tools-options.ts';
import {
  environmentNeededBy,
  stepsNeededBy,
  toolsNeededBy,
  type NeededStep,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type {
  OutputWriter,
  PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { OTHER_CHECKS_TASKS, } from './ci-push-checks-plan-package-inputs.ts';

//region What a shard tests with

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
