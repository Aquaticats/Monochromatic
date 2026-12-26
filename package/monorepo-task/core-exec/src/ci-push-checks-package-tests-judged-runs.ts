/**
 The runs of one package's tasks and their verdicts: its type check and its unit tests, its window test and its other test
 tasks.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import { filePartCommandOf, } from './ci-push-checks-package-test-files-run.ts';
import {
  failingLinesOf,
  partRedReasonOf,
  redReasonOf,
  typeCheckRedReasonOf,
  type PackageTestRun,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
import { windowTestRedReasonOf, } from './ci-push-checks-package-tests-window.ts';

//region What the tasks are run with

/**
 What runs a package's tasks, tells the time and prints.
 */
export type RunTools = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Runs one package's type check task.
   */
  readonly runTypeCheck: (task: string,) => Promise<PackageTestRun>;
  /**
   Runs one package's unit test task.
   */
  readonly runTest: PackageTestRunner;
  /**
   Runs one part of one package's unit test files.
   */
  readonly runTestFiles?: (request: {
    readonly folder: string;
    readonly files: readonly string[];
    readonly cwd: string;
  },) => Promise<PackageTestRun>;
  /**
   Runs one package's window test task.
   */
  readonly runWindowTest: (task: string,) => Promise<PackageTestRun>;
  /**
   Runs one of a package's other test, check or verify tasks, with the variables that package's tests are given.
   */
  readonly runTestTask: (request: {
    readonly folder: string;
    readonly task: string;
  },) => Promise<PackageTestRun>;
  /**
   Reads the moment, in milliseconds since the epoch.
   */
  readonly now: () => number;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
};

//endregion What the tasks are run with

//region The runs

/**
 What one run of a package's task left: why it is red and the lines that say so.
 */
export type JudgedRun = {
  /**
   Why it is red, or an empty string.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   The task reference that was run, or the part's discovery command when it ran unit test files.
   */
  readonly task: string;
  /**
   The command that runs again what failed, when no Pants task does.
   */
  readonly repeatCommand?: string;
};

/**
 One run of a package's task with its verdict.

 @param run - the task's status and output

 @param reason - why the run is red, or an empty string

 @param task - the task reference that was run

 @param failingLines - the lines that say what failed, defaulting to those read from the run's output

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
  failingLines = failingLinesOf({ output: run.output, },),
}: {
  readonly run: PackageTestRun;
  readonly reason: string;
  readonly task: string;
  readonly failingLines?: readonly string[];
},): JudgedRun {
  return {
    reason,
    failingLines: reason === '' ? [] : failingLines,
    task,
  };
}

/**
 Runs one of a package's other test, check or verify tasks, says how long it took and judges it. The line that says how
 long is what a change of the list of tasks no job runs is decided by.

 @param folder - the package

 @param task - the task reference

 @param tools - what the shard checks with

 @returns the run judged, its reason naming the task

 @example
 ```ts
 await judgedTestTaskOf({ folder: 'package/a/core', task: '//package/a/core:test:scripts', tools });
 ```
 */
async function judgedTestTaskOf({
  folder,
  task,
  tools,
}: {
  readonly folder: string;
  readonly task: string;
  readonly tools: RunTools;
},): Promise<JudgedRun> {
  /**
   When the task started.
   */
  const startedAt = tools.now();
  /**
   What the task left.
   */
  const run = await tools.runTestTask({
    folder,
    task,
  },);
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
 Runs one part of one package's unit test files and judges it, naming its files and the command that runs them again.

 @param folder - the package

 @param files - the part's unit test files, relative to the package folder

 @param tools - what the shard checks with

 @returns the run judged

 @throws When the tools have no file part runner

 @example
 ```ts
 await judgedPartOf({ folder: 'package/a/core', files: ['src/a.unit.test.ts'], tools });
 ```
 */
async function judgedPartOf({
  folder,
  files,
  tools,
}: {
  readonly folder: string;
  readonly files: readonly string[];
  readonly tools: RunTools;
},): Promise<JudgedRun> {
  if (tools.runTestFiles === undefined) throw new Error('the tools name no runner for a part of a package\'s unit test files',);
  /**
   What running the part left.
   */
  const run = await tools.runTestFiles({
    folder,
    files,
    cwd: tools.cwd,
  },);
  /**
   Why it is red, or an empty string.
   */
  const reason = partRedReasonOf({ run, },);
  /**
   The command that runs this part again.
   */
  const command = filePartCommandOf({
    folder,
    files,
  },);
  return {
    reason: reason === '' ? '' : `${command}: ${reason}`,
    failingLines: reason === ''
      ? []
      : [
        `part files: ${files.join(' ',)}`,
        ...failingLinesOf({ output: run.output, },),
      ],
    task: command,
    repeatCommand: command,
  };
}

/**
 Runs a package's type check, then its unit tests, then its window test, then its other test tasks, each whatever the
 ones before answered, so one push names everything red. Where the unit test task is what builds the package, it comes
 before the type check, which may read that build. For one part of a package's unit test files, only its files run and,
 on the part that carries the package's other work, the type check, window test and other tasks.

 @param folder - the package

 @param typeCheckTask - its type check task, or an empty string

 @param typeCheckPrints - whether a passing type check prints a line of the compiler

 @param runsTests - whether its unit test task runs

 @param testsFirst - whether that task comes before the type check

 @param windowTestTask - its window test task, or an empty string

 @param testTasks - its other test, check and verify tasks

 @param lintTasks - its other lint tasks

 @param tools - what the shard checks with

 @param unitTestFiles - the part's files when this runs one part of the package's unit test files

 @param otherWork - whether this run also does what the package has beside its unit test files

 @returns each run judged, in the order they ran

 @example
 ```ts
 await judgedRunsOf({
   folder: 'package/a/core',
   typeCheckTask: '',
   typeCheckPrints: false,
   runsTests: true,
   testsFirst: false,
   windowTestTask: '',
   testTasks: [],
   lintTasks: [],
   tools,
 });
 ```
 */
export async function judgedRunsOf({
  folder,
  typeCheckTask,
  typeCheckPrints,
  runsTests,
  testsFirst,
  windowTestTask,
  testTasks,
  lintTasks,
  tools,
  unitTestFiles,
  otherWork = true,
}: {
  readonly folder: string;
  readonly typeCheckTask: string;
  readonly typeCheckPrints: boolean;
  readonly runsTests: boolean;
  readonly testsFirst: boolean;
  readonly windowTestTask: string;
  readonly testTasks: readonly string[];
  readonly lintTasks?: readonly string[];
  readonly tools: RunTools;
  readonly unitTestFiles?: readonly string[];
  readonly otherWork?: boolean;
},): Promise<readonly JudgedRun[]> {
  /**
   The runs so far.
   */
  const runs: JudgedRun[] = [];
  /**
   Runs the type check, when there is one and this part does that work.
   */
  async function checkTypes(): Promise<void> {
    if ((!otherWork) || (typeCheckTask === '')) return;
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
  if (!testsFirst) await checkTypes();
  if (runsTests) {
    if (unitTestFiles === undefined) {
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
    else {
      runs.push(await judgedPartOf({
        folder,
        files: unitTestFiles,
        tools,
      },),);
    }
  }
  if (testsFirst) await checkTypes();
  /* oxlint-disable eslint/no-await-in-loop -- the lint tasks share the checkout's build outputs, so they run one after another. */
  for (const task of otherWork ? (lintTasks ?? []) : []) {
    runs.push(await judgedTestTaskOf({
      folder,
      task,
      tools,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (otherWork && (windowTestTask !== '')) {
    /**
     What the window test left.
     */
    const run = await tools.runWindowTest(windowTestTask,);
    runs.push(judgedRunOf({
      run,
      reason: windowTestRedReasonOf({ run, },),
      task: windowTestTask,
    },),);
  }
  /* oxlint-disable eslint/no-await-in-loop -- the tasks share the checkout's build outputs, so they run one after another. */
  for (const task of otherWork ? testTasks : []) {
    runs.push(await judgedTestTaskOf({
      folder,
      task,
      tools,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return runs;
}

//endregion The runs
