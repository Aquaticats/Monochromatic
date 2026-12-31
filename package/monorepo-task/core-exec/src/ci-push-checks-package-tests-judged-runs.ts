/**
 The runs of one package's tasks and their verdicts: its type check and its unit tests, its window test and its other test
 tasks.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import { filePartCommandOf, } from './ci-push-checks-package-test-files-run.ts';
import {
  judgedJointTasksOf,
  judgedRunOf,
  judgedTestTaskOf,
} from './ci-push-checks-package-tests-joint-tasks.ts';
import {
  failingLinesOf,
  partRedReasonOf,
  redReasonOf,
  typeCheckRedReasonOf,
  type OutputWriter,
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
   Where the run's output goes, when it is buffered for its own group.
   */
  readonly write?: OutputWriter;
  /**
   Runs one package's type check task.
   */
  readonly runTypeCheck: (
    task: string,
    write?: OutputWriter,
  ) => Promise<PackageTestRun>;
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
    readonly write?: OutputWriter;
  },) => Promise<PackageTestRun>;
  /**
   Runs one package's window test task.
   */
  readonly runWindowTest: (
    task: string,
    write?: OutputWriter,
  ) => Promise<PackageTestRun>;
  /**
   Runs one of a package's other test, check or verify tasks, with the variables that package's tests are given.
   */
  readonly runTestTask: (request: {
    readonly folder: string;
    readonly task: string;
    readonly write?: OutputWriter;
  },) => Promise<PackageTestRun>;
  /**
   Runs several of a package's other test, check, verify or lint tasks together in one Pants call.
   */
  readonly runTestTasks: (request: {
    readonly folder: string;
    readonly tasks: readonly string[];
    readonly cwd: string;
    readonly write?: OutputWriter;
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
    ...(tools.write === undefined ? {} : { write: tools.write, }),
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

 @param serialTaskReasons - the tasks that run alone, by task reference

 @param taskReachedAddresses - the normalized Pants addresses each task and its same-package dependencies name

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
  serialTaskReasons = new Map(),
  taskReachedAddresses = new Map(),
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
  readonly serialTaskReasons?: ReadonlyMap<string, string>;
  readonly taskReachedAddresses?: ReadonlyMap<string, readonly string[]>;
  readonly tools: RunTools;
  readonly unitTestFiles?: readonly string[];
  readonly otherWork?: boolean;
},): Promise<readonly JudgedRun[]> {
  /**
   The runs so far.
   */
  const runs: JudgedRun[] = [];
  /**
   What the package's earlier Pants calls printed, for tasks they ran and Pants cached.
   */
  const earlierOutputs: string[] = [];
  /**
   Runs the type check, when there is one and this part does that work.
   */
  async function checkTypes(): Promise<void> {
    if ((!otherWork) || (typeCheckTask === '')) return;
    /**
     What the type check left.
     */
    const run = await tools.runTypeCheck(
      typeCheckTask,
      tools.write,
    );
    earlierOutputs.push(run.output,);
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
        ...(tools.write === undefined ? {} : { write: tools.write, }),
      },);
      earlierOutputs.push(run.output,);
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
  /**
   The lint tasks this run works through.
   */
  const workLints = otherWork ? (lintTasks ?? []) : [];
  /**
   The other test tasks this run works through.
   */
  const workTests = otherWork ? testTasks : [];
  /**
   The lint tasks kept out of the joint call.
   */
  const serialLintTasks = workLints.filter(function isSerial(task: string,): boolean {
    return serialTaskReasons.has(task,);
  },);
  /**
   The other test tasks kept out of the joint call.
   */
  const serialTestTasks = workTests.filter(function isSerial(task: string,): boolean {
    return serialTaskReasons.has(task,);
  },);
  /**
   The lint tasks the joint call may run beside each other.
   */
  const parallelLintTasks = workLints.filter(function isParallel(task: string,): boolean {
    return !serialTaskReasons.has(task,);
  },);
  /**
   The other test tasks the joint call may run beside each other.
   */
  const parallelTestTasks = workTests.filter(function isParallel(task: string,): boolean {
    return !serialTaskReasons.has(task,);
  },);
  /**
   The tasks one Pants call runs together, at the lint position when it holds a lint task, or after the window test when
   only test tasks may share a call.
   */
  const jointTasks = [
    ...parallelLintTasks,
    ...parallelTestTasks,
  ];
  /**
   Whether the joint call runs at the lint position.
   */
  const jointAtLint = (jointTasks.length >= 2) && (parallelLintTasks.length > 0);
  /**
   Whether the joint call runs at the test position.
   */
  const jointAtTest = (jointTasks.length >= 2) && (parallelLintTasks.length === 0);
  /**
   The lint tasks that run one at a time.
   */
  const singleLintTasks = jointAtLint ? serialLintTasks : workLints;
  /**
   The other test tasks that run one at a time.
   */
  const singleTestTasks = (jointAtLint || jointAtTest) ? serialTestTasks : workTests;
  /* oxlint-disable eslint/no-await-in-loop -- the tasks kept alone share the checkout's build outputs, so they run one after another. */
  for (const task of singleLintTasks) {
    runs.push(await judgedTestTaskOf({
      folder,
      task,
      tools,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (jointAtLint) {
    /**
     What the one call of the package's other tasks left.
     */
    const jointRuns = await judgedJointTasksOf({
      folder,
      tasks: jointTasks,
      earlierOutputs,
      taskReachedAddresses,
      tools,
    },);
    runs.push(...jointRuns,);
  }
  if (otherWork && (windowTestTask !== '')) {
    /**
     What the window test left.
     */
    const run = await tools.runWindowTest(
      windowTestTask,
      tools.write,
    );
    earlierOutputs.push(run.output,);
    runs.push(judgedRunOf({
      run,
      reason: windowTestRedReasonOf({ run, },),
      task: windowTestTask,
    },),);
  }
  if (jointAtTest) {
    /**
     What the one call of the package's other tasks left.
     */
    const jointRuns = await judgedJointTasksOf({
      folder,
      tasks: jointTasks,
      earlierOutputs,
      taskReachedAddresses,
      tools,
    },);
    runs.push(...jointRuns,);
  }
  /* oxlint-disable eslint/no-await-in-loop -- the tasks kept alone share the checkout's build outputs, so they run one after another. */
  for (const task of singleTestTasks) {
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
