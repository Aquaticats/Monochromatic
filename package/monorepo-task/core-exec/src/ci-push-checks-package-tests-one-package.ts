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
  typeCheckRedReasonOf,
  type PackageTestRun,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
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
   How long its builds, type check and tests took, in milliseconds.
   */
  readonly milliseconds: number;
};

//endregion What a package's run answers

//region What a package is run with

/**
 Why one package's tests cannot run after one of its builds.
 */
type BuildRefusal = {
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
function buildRefusalOf({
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
export type ShardTools = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one folder as an imported dependency, once a run however many packages import it.
   */
  readonly build: (folder: string,) => Promise<OxlintProgramAnswer>;
  /**
   Runs, in order, the builds of one package that come before its own tests.
   */
  readonly ownBuildsOf: (folder: string,) => Promise<readonly (() => Promise<OxlintProgramAnswer>)[]>;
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
  /**
   Runs one package's type check task.
   */
  readonly runTypeCheck: (task: string,) => Promise<PackageTestRun>;
  /**
   Runs one package's unit test task.
   */
  readonly runTest: PackageTestRunner;
  /**
   Runs one of a package's other test, check or verify tasks.
   */
  readonly runTestTask: (task: string,) => Promise<PackageTestRun>;
  /**
   Reads the moment, in milliseconds since the epoch.
   */
  readonly now: () => number;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
};

/**
 What one run of a package's task left: why it is red and the lines that say so.
 */
type JudgedRun = {
  /**
   Why it is red, or an empty string.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   The task reference that was run.
   */
  readonly task: string;
};

/**
 One run of a package's task with its verdict.

 @param run - the task's status and output

 @param reason - why the run is red, or an empty string

 @param task - the task reference that was run

 @returns the reason and the failing lines, none for a green run, and the task

 @example
 ```ts
 judgedRunOf({ run: { status: 0, output: '' }, reason: '', task: '//package/a/core:test:unit' });
 ```
 */
function judgedRunOf({
  run,
  reason,
  task,
}: {
  readonly run: PackageTestRun;
  readonly reason: string;
  readonly task: string;
},): JudgedRun {
  return {
    reason,
    failingLines: reason === '' ? [] : failingLinesOf({ output: run.output, },),
    task,
  };
}

/**
 Runs one of a package's other test, check or verify tasks, says how long it took and judges it. The line that says how
 long is what a change of the list of tasks no job runs is decided by.

 @param task - the task reference

 @param tools - what the shard checks with

 @returns the run judged, its reason naming the task

 @example
 ```ts
 await judgedTestTaskOf({ task: '//package/a/core:test:scripts', tools });
 ```
 */
async function judgedTestTaskOf({
  task,
  tools,
}: {
  readonly task: string;
  readonly tools: ShardTools;
},): Promise<JudgedRun> {
  /**
   When the task started.
   */
  const startedAt = tools.now();
  /**
   What the task left.
   */
  const run = await tools.runTestTask(task,);
  tools.print(`task-time ${task} ${String(tools.now() - startedAt,)}`,);
  /**
   Why it is red, or an empty string.
   */
  const reason = redReasonOf({ run, },);
  return judgedRunOf({
    run,
    reason: reason === '' ? '' : `${task}: ${reason}`,
    task,
  },);
}

/**
 Runs a package's type check, then its unit tests, then its other test tasks, each whatever the one before answered, so
 one push names everything red.

 @param folder - the package

 @param typeCheckTask - its type check task, or an empty string

 @param typeCheckPrints - whether a passing type check prints a line of the compiler

 @param runsTests - whether its unit test task runs

 @param testTasks - its other test, check and verify tasks

 @param tools - what the shard checks with

 @returns each run judged, in the order they ran

 @example
 ```ts
 await judgedRunsOf({
   folder: 'package/a/core',
   typeCheckTask: '',
   typeCheckPrints: false,
   runsTests: true,
   testTasks: [],
   tools,
 });
 ```
 */
async function judgedRunsOf({
  folder,
  typeCheckTask,
  typeCheckPrints,
  runsTests,
  testTasks,
  tools,
}: {
  readonly folder: string;
  readonly typeCheckTask: string;
  readonly typeCheckPrints: boolean;
  readonly runsTests: boolean;
  readonly testTasks: readonly string[];
  readonly tools: ShardTools;
},): Promise<readonly JudgedRun[]> {
  /**
   The runs so far.
   */
  const runs: JudgedRun[] = [];
  if (typeCheckTask !== '') {
    /**
     What the type check left.
     */
    const run = await tools.runTypeCheck(typeCheckTask,);
    runs.push(judgedRunOf({
      run,
      reason: typeCheckRedReasonOf({
        run,
        prints: typeCheckPrints,
      },),
      task: typeCheckTask,
    },),);
  }
  if (runsTests) {
    /**
     What the test task left.
     */
    const run = await tools.runTest({
      folder,
      cwd: tools.cwd,
    },);
    runs.push(judgedRunOf({
      run,
      reason: redReasonOf({ run, },),
      task: packageUnitTestTaskOf({ folder, },),
    },),);
  }
  /* oxlint-disable eslint/no-await-in-loop -- the tasks share the checkout's build outputs, so they run one after another. */
  for (const task of testTasks) {
    runs.push(await judgedTestTaskOf({
      task,
      tools,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return runs;
}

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
}: {
  readonly folder: string;
  readonly tools: ShardTools;
},): Promise<Omit<PackageTestOutcome, 'milliseconds'>> {
  /**
   Which of the package's tasks the check runs.
   */
  const {
    typeCheckTask,
    typeCheckPrints,
    unitTestTask,
    testTasks,
  } = await tools.checksOf(folder,);
  // A package with no task is run as if it had tests, which fails, so a red package stays red when its targets go.
  /**
   Whether the package's unit test task runs.
   */
  const runsTests = (unitTestTask !== '') || ((typeCheckTask === '') && (testTasks.length === 0));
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
  const ownBuilds: readonly (() => Promise<OxlintProgramAnswer>)[] = (runsTests || (testTasks.length > 0))
    ? await tools.ownBuildsOf(folder,)
    : layout.filter(function isOwn(buildFolder: string,): boolean {
      return buildFolder === folder;
    },)
      .map(function readByTheTypeCheck(buildFolder: string,) {
        return async function build(): Promise<OxlintProgramAnswer> {
          return await tools.build(buildFolder,);
        };
      },);
  /**
   Everything run before the checks, in order: the tasks and images the package needs, its imported dependencies' builds,
   its own.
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
    ...ownBuilds
      .map(function own(build: () => Promise<OxlintProgramAnswer>,) {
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
    testTasks,
    tools,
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
  return {
    folder,
    verdict: reason === '' ? 'passed' : 'failed',
    reason,
    failingLines: runs.flatMap(function linesOfRun(run: JudgedRun,): readonly string[] {
      return run.failingLines;
    },),
    redTasks: runs.filter(function failed(run: JudgedRun,): boolean {
      return run.reason !== '';
    },)
      .map(function taskOfRun(run: JudgedRun,): string {
        return run.task;
      },),
  };
}

//endregion What a package is run with
