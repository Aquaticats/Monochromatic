/**
 The runs of one package's tasks and their verdicts: its type check and its unit tests, its window test and its other test
 tasks.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { packageUnitTestTaskOf, } from './ci-push-checks-package-tests-targets.ts';
import { filePartCommandOf, } from './ci-push-checks-package-test-files-run.ts';
import {
  completedTargetMillisecondsOf,
  taskTargetAddressOf,
} from './ci-push-checks-package-tests-joint-call.ts';
import {
  failingLinesOf,
  PANTS_RAN_NOTHING,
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
   Runs several of a package's other test, check, verify or lint tasks together in one Pants call.
   */
  readonly runTestTasks: (request: {
    readonly folder: string;
    readonly tasks: readonly string[];
    readonly cwd: string;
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
 Runs a package's other tasks together in one Pants call, reading each task's time from Pants' own completed lines. A
 call that is red, or that printed no completed line for a task or any target it runs after, runs each task once more
 alone so the culprit is named with its own output and its time is measured on its own.

 @param folder - the package

 @param tasks - the task references to run together

 @param earlierOutputs - what the package's earlier Pants calls printed, for tasks they ran and Pants cached

 @param taskReachedAddresses - the normalized Pants addresses each task and its same-package dependencies name

 @param tools - what the shard checks with

 @returns each task judged, in the order given

 @example
 ```ts
 await judgedJointTasksOf({ folder: 'package/a/core', tasks: ['//package/a/core:test:scripts'], earlierOutputs: [], taskReachedAddresses: new Map(), tools });
 ```
 */
async function judgedJointTasksOf({
  folder,
  tasks,
  earlierOutputs,
  taskReachedAddresses,
  tools,
}: {
  readonly folder: string;
  readonly tasks: readonly string[];
  readonly earlierOutputs: readonly string[];
  readonly taskReachedAddresses: ReadonlyMap<string, readonly string[]>;
  readonly tools: RunTools;
},): Promise<readonly JudgedRun[]> {
  /**
   What the joint call left.
   */
  const run = await tools.runTestTasks({
    folder,
    tasks,
    cwd: tools.cwd,
  },);
  /**
   Milliseconds each target took in the joint call, from Pants' own completed lines.
   */
  const jointCompleted = completedTargetMillisecondsOf({ output: run.output, },);
  /**
   Milliseconds each target took in the package's earlier calls, from Pants' own completed lines.
   */
  const earlierCompleted = new Map<string, number>();
  for (const earlierOutput of earlierOutputs) {
    for (const [address, milliseconds,] of completedTargetMillisecondsOf({ output: earlierOutput, },)) {
      if (!earlierCompleted.has(address,)) {
        earlierCompleted.set(
          address,
          milliseconds,
        );
      }
    }
  }
  /**
   The normalized Pants addresses one task and its same-package dependencies name.
   */
  function reachedAddressesOf(task: string,): readonly string[] {
    return taskReachedAddresses.get(task,)
      ?? [taskTargetAddressOf({ task, },),];
  }
  /**
   Whether Pants printed a completed line in either call for one task or one of the targets it runs after.
   */
  function ranInACall(task: string,): boolean {
    return reachedAddressesOf(task,)
      .some(function hasCompleted(address: string,): boolean {
        return jointCompleted.has(address,) || earlierCompleted.has(address,);
      },);
  }
  /**
   Milliseconds Pants reported for one task, or the sum of its completed dependencies when Pants cached its own line.
   */
  function millisecondsOfTask(task: string,): number {
    /**
     The task's own normalized Pants address.
     */
    const own = taskTargetAddressOf({ task, },);
    /**
     The task's own time from the joint call or an earlier call, when Pants printed it.
     */
    const ownMilliseconds = jointCompleted.get(own,)
      ?? earlierCompleted.get(own,);
    if (ownMilliseconds !== undefined) return ownMilliseconds;
    /**
     Sum of the task's dependencies' times Pants printed.
     */
    const total = { milliseconds: 0, };
    for (const address of reachedAddressesOf(task,)) {
      if (address === own) continue;
      /**
       The dependency's time from the joint call or an earlier call.
       */
      const dependencyMilliseconds = jointCompleted.get(address,)
        ?? earlierCompleted.get(address,);
      if (dependencyMilliseconds !== undefined) total.milliseconds += dependencyMilliseconds;
    }
    return total.milliseconds;
  }
  /**
   Whether the call printed Pants' line that it ran no target.
   */
  const ranNothing = run.output
    .includes(PANTS_RAN_NOTHING,);
  /**
   Whether the call passed and every task or a target it runs after has a completed line.
   */
  const passed = (run.stoppedAfterMilliseconds === undefined)
    && (run.status === 0)
    && (!ranNothing)
    && tasks.every(ranInACall,);
  if (passed) {
    return tasks.map(function passedTask(task: string,): JudgedRun {
      tools.print(`task-time ${task} ${String(millisecondsOfTask(task,),)}`,);
      return judgedRunOf({
        run: {
          status: 0,
          output: '',
        },
        reason: '',
        task,
      },);
    },);
  }
  /**
   Each task run again alone, in order, so a red one is named with its own output.
   */
  const runs: JudgedRun[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each task runs alone so its own output names it. */
  for (const task of tasks) {
    runs.push(await judgedTestTaskOf({
      folder,
      task,
      tools,
    },),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return runs;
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
    const run = await tools.runTypeCheck(typeCheckTask,);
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
    const run = await tools.runWindowTest(windowTestTask,);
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
