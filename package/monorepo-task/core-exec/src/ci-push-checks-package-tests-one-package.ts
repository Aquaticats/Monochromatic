/**
 One package of a shard: the tasks and images its needs name, the builds before its checks, its TypeScript type check, its
 `test.unit` target and its other test, check and verify tasks, judged.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { OxlintProgramAnswer, } from './ci-push-checks-oxlint-program.ts';
import { textIfPresent, } from './ci-push-checks-oxlint-workspace-packages.ts';
import {
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import {
  buildLayoutOf,
  type OwnBuilds,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import type { NeededStep, } from './ci-push-checks-package-tests-runner-needs.ts';
import {
  packageUnitTestTaskOf,
  type PackageTasks,
} from './ci-push-checks-package-tests-targets.ts';
import {
  failingLinesOf,
  redReasonOf,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  judgedRunsOf,
  type JudgedRun,
  type RunTools,
} from './ci-push-checks-package-tests-judged-runs.ts';
import type { PackageTestWork, } from './ci-push-checks-package-test-parts-of-packages.ts';
import { join, } from 'node:path';

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region What a package's run answers

/**
 What became of one package of a shard.
 */
export type PackageTestOutcome = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   Whether its type check and tests passed, one of them failed, or none was run.
   */
  readonly verdict: 'passed' | 'failed' | 'not-looked-at';
  /**
   Why it is red, or an empty string for a pass.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   The task references that run again what failed, none for a pass or a package never started.
   */
  readonly redTasks: readonly string[];
  /**
   Commands that run again what failed where no Pants task does, such as one part of a package's unit test files.
   */
  readonly redCommands?: readonly string[];
  /**
   The part's one-based number, absent for a whole package.
   */
  readonly partIndex?: number;
  /**
   How many parts the package has, absent for a whole package.
   */
  readonly partCount?: number;
  /**
   The part's unit test files, relative to the package folder, absent for a whole package.
   */
  readonly files?: readonly string[];
  /**
   How long its builds, type check and tests took, in milliseconds.
   */
  readonly milliseconds: number;
  /**
   The task limit that stopped one of its tasks, absent when every task ended by itself.
   */
  readonly stoppedAfterMilliseconds?: number;
};

//endregion What a package's run answers

//region What a package is run with

/**
 Why one package's tests cannot run after one of its builds.
 */
export type BuildRefusal = {
  /**
   Whether the build failed or could not be done here at all.
   */
  readonly verdict: 'failed' | 'not-looked-at';
  /**
   Why, in words a reader acts on.
   */
  readonly reason: string;
  /**
   What the build printed.
   */
  readonly output: string;
  /**
   The task reference that does the step again.
   */
  readonly task: string;
};

/**
 Whether one step before a package's tests keeps them from running.

 @param built - what the step left

 @param named - what was built or run, as the package under test would call it

 @param task - the task reference that does the step again

 @returns why the tests cannot run, or nothing

 @example
 ```ts
 buildRefusalOf({ built: { status: 1, stdout: '' }, named: 'it', task: '//package/a/core:build' });
 ```
 */
export function buildRefusalOf({
  built,
  named,
  task,
}: {
  readonly built: OxlintProgramAnswer;
  readonly named: string;
  readonly task: string;
},): Absence<BuildRefusal> {
  if (built.unavailable !== undefined) {
    return present({
      verdict: 'not-looked-at',
      reason: `${named} cannot be built here: ${built.unavailable}`,
      output: built.stdout,
      task,
    },);
  }
  if (built.status === 0) return NOTHING_FOUND;
  return present({
    verdict: 'failed',
    reason: `${named} failed with exit status ${String(built.status,)}`,
    output: built.stdout,
    task,
  },);
}

/**
 Meets one need of a package's tests: runs a Pants task, or pulls a container image.
 */
export type NeededStepRunner = (request: {
  readonly step: NeededStep;
  readonly cwd: string;
}) => Promise<PackageTestRun>;

/**
 Reads what one package's `BUILD` file declares.
 */
export type PackageTargetsReader = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<ReadonlyMap<string, BuildTarget>>;

/**
 The targets one package's `BUILD` file declares.

 @param folder - the package

 @param cwd - the checkout root

 @returns its targets, none when it has no `BUILD` file

 @example
 ```ts
 await packageTargetsOf({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function packageTargetsOf({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<ReadonlyMap<string, BuildTarget>> {
  return targetsIn(await textIfPresent({
    path: join(
      cwd,
      folder,
      'BUILD',
    ),
  },),);
}

/**
 What every package of one shard is checked with.
 */
export type ShardTools = RunTools & {
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one folder as an imported dependency, once a run however many packages import it.
   */
  readonly build: (
    folder: string,
    useFullBuild?: boolean,
  ) => Promise<OxlintProgramAnswer>;
  /**
   Runs one part of one package's unit test files.
   */
  readonly runTestFiles: (request: {
    readonly folder: string;
    readonly files: readonly string[];
    readonly cwd: string;
  },) => Promise<PackageTestRun>;
  /**
   Reads the builds of one package that come before its own tests.
   */
  readonly ownBuildsOf: (folder: string,) => Promise<OwnBuilds>;
  /**
   Reads the folders whose build targets a package's `test.unit` task declares, except its own.
   */
  readonly unitTestBuildFoldersOf: (folder: string,) => Promise<readonly string[]>;
  /**
   What one package needs done before its tests.
   */
  readonly stepsOf: (folder: string,) => readonly NeededStep[];
  /**
   Does one such step, once a run.
   */
  readonly runNeeded: (step: NeededStep,) => Promise<PackageTestRun>;
  /**
   Reads which of one package's tasks the check runs.
   */
  readonly checksOf: (folder: string,) => Promise<PackageTasks>;
};

/**
 Builds what one package needs, type checks it and runs its tests.

 @param folder - the package

 @param tools - what the shard tests with

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOf({ folder: 'package/a/core', tools });
 ```
 */
export async function outcomeOf({
  folder,
  tools,
  work,
}: {
  readonly folder: string;
  readonly tools: ShardTools;
  readonly work?: PackageTestWork;
},): Promise<Omit<PackageTestOutcome, 'milliseconds'>> {
  /**
   Whether this run is one part of a packaged divided by time.
   */
  const split = (work?.partCount ?? 1) > 1;
  /**
   Whether the plan narrowed this package's unit test files to the ones that reach a change.
   */
  const narrowed = work?.selection?.all === false;
  /**
   The part's unit test files when this is one part.
   */
  const partFiles = work?.files ?? [];
  /**
   The part's fields an outcome carries, none for a whole package.
   */
  const partFields = split
    ? {
      partIndex: work?.partIndex ?? 1,
      partCount: work?.partCount ?? 1,
      files: partFiles,
    }
    : {};
  /**
   Which of the package's tasks the check runs.
   */
  const {
    typeCheckTask,
    typeCheckPrints,
    unitTestTask,
    windowTestTask,
    testTasks,
    lintTasks,
    serialTaskReasons,
    taskReachedAddresses,
  } = await tools.checksOf(folder,);
  if (narrowed && (partFiles.length === 0) && (!(work?.includesOtherWork ?? true))) {
    return {
      folder,
      verdict: 'passed',
      reason: '',
      failingLines: [],
      redTasks: [],
      ...partFields,
    };
  }
  if (split && (!narrowed) && (partFiles.length === 0)) {
    return {
      folder,
      verdict: 'failed',
      reason: `its part ${String(work?.partIndex ?? 1,)}/${String(work?.partCount ?? 1,)} has no unit test files`,
      failingLines: [],
      redTasks: [],
      ...partFields,
    };
  }
  // A package with no task is run as if it had tests, which fails, so a red package stays red when its targets go.
  /**
   Whether the package's unit test task runs.
   */
  const runsTests = (!(narrowed && (partFiles.length === 0)))
    && (split
      || (unitTestTask !== '')
      || ((typeCheckTask === '')
        && (windowTestTask === '')
        && (testTasks.length === 0)
        && (lintTasks.length === 0)));
  /**
   The builds of the workspace packages this one imports, in order.
   */
  const layout = await buildLayoutOf({
    folder,
    cwd: tools.cwd,
    needsOf: tools.needsOf,
  },);
  /**
   The builds of the package itself: what its tests are built by, or, for a package only type checked here, what its own
   imports read.
   */
  const own: OwnBuilds = runsTests
    ? await tools.ownBuildsOf(folder,)
    : {
      testsRunThem: false,
      builds: layout.filter(function isOwn(buildFolder: string,): boolean {
        return buildFolder === folder;
      },)
        .map(function readByTheTypeCheck(buildFolder: string,) {
          return async function build(): Promise<OxlintProgramAnswer> {
            return await tools.build(buildFolder,);
          };
        },),
    };
  /**
   The folders whose build targets its unit test task declares, when this runs one part of the package.
   */
  const unitTestBuildFolders = (split || narrowed) ? await tools.unitTestBuildFoldersOf(folder,) : [];
  /**
   Everything run before the checks, in order: the tasks and images the package needs, its imported dependencies' builds,
   the builds its unit test task declares, its own.
   */
  const steps: readonly (() => Promise<Absence<BuildRefusal>>)[] = [
    ...tools.stepsOf(folder,)
      .map(function needed(need: NeededStep,) {
        return async function meetNeed(): Promise<Absence<BuildRefusal>> {
          /**
           What doing it left.
           */
          const ran = await tools.runNeeded(need,);
          return buildRefusalOf({
            built: {
              // A Pants run that ran no target ends with status 0 and met nothing; a pull has no such line.
              status: redReasonOf({ run: ran, },) === '' ? 0 : ran.status || 1,
              stdout: ran.output,
            },
            named: need.kind === 'task'
              ? `${need.target}, which its tests need,`
              : `pulling ${need.target}, which its tests need,`,
            // A pulled image is no task; the package's tests are what to run again once the registry answers.
            task: need.kind === 'task' ? need.target : packageUnitTestTaskOf({ folder, },),
          },);
        };
      },),
    ...layout.filter(function isImported(buildFolder: string,): boolean {
      return buildFolder !== folder;
    },)
      .map(function imported(buildFolder: string,) {
        return async function buildImported(): Promise<Absence<BuildRefusal>> {
          return buildRefusalOf({
            built: await tools.build(buildFolder,),
            named: `the build of its imported dependency ${buildFolder}`,
            task: `//${buildFolder}:build`,
          },);
        };
      },),
    // A test task that builds the package itself is left to do it, which saves a second start of Pants and a second build.
    // A part of a package runs its files through the discovery program, so it builds the package itself first.
    ...unitTestBuildFolders.map(function unitTestBuild(buildFolder: string,) {
      return async function buildUnitTestDependency(): Promise<Absence<BuildRefusal>> {
        return buildRefusalOf({
          built: await tools.build(
            buildFolder,
            true,
          ),
          named: `the build of ${buildFolder}, which its unit test task needs,`,
          task: `//${buildFolder}:build`,
        },);
      };
    },),
    ...((!(split || narrowed)) && own.testsRunThem ? [] : own.builds)
      .map(function building(build: () => Promise<OxlintProgramAnswer>,) {
        return async function buildSelf(): Promise<Absence<BuildRefusal>> {
          return buildRefusalOf({
            built: await build(),
            named: 'its build',
            task: `//${folder}:build`,
          },);
        };
      },),
  ];
  /* oxlint-disable eslint/no-await-in-loop -- a build may import the one before it, so they run in order. */
  for (const step of steps) {
    /**
     Why the tests cannot run, when this step says so.
     */
    const refusal = await step();
    if (!refusal.present) continue;
    /**
     The refusal's own words, and what the step printed.
     */
    const {
      verdict,
      reason,
      output,
      task,
    } = refusal.value;
    if (output !== '') tools.print(output.trimEnd(),);
    return {
      folder,
      verdict,
      reason,
      failingLines: failingLinesOf({ output, },),
      redTasks: [task,],
      ...partFields,
    };
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   What the type check and the tests left.
   */
  const runs = await judgedRunsOf({
    folder,
    typeCheckTask,
    typeCheckPrints,
    runsTests,
    testsFirst: (split || narrowed) ? false : own.testsRunThem,
    windowTestTask,
    testTasks,
    lintTasks,
    serialTaskReasons,
    taskReachedAddresses,
    tools,
    ...((split || narrowed) ? { unitTestFiles: partFiles, } : {}),
    ...(split && (!(work?.includesOtherWork ?? true)) ? { otherWork: false, } : {}),
  },);
  /**
   Every reason the package is red, in the order the runs gave them.
   */
  const reason = runs.map(function reasonOfRun(run: JudgedRun,): string {
    return run.reason;
  },)
    .filter(function isRed(text: string,): boolean {
      return text !== '';
    },)
    .join('; ',);
  /**
   The commands that run again what failed.
   */
  const redCommands = runs.filter(function failed(run: JudgedRun,): boolean {
    return (run.reason !== '') && (run.repeatCommand !== undefined);
  },)
    .map(function commandOfRun(run: JudgedRun,): string {
      return run.repeatCommand ?? '';
    },);
  return {
    folder,
    verdict: reason === '' ? 'passed' : 'failed',
    reason,
    failingLines: runs.flatMap(function linesOfRun(run: JudgedRun,): readonly string[] {
      return run.failingLines;
    },),
    redTasks: runs.filter(function failed(run: JudgedRun,): boolean {
      return (run.reason !== '') && (run.repeatCommand === undefined);
    },)
      .map(function taskOfRun(run: JudgedRun,): string {
        return run.task;
      },),
    ...(redCommands.length === 0 ? {} : { redCommands, }),
    ...partFields,
  };
}

//endregion What a package is run with
