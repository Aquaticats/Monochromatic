/**
 The inspections of the Rust tests check: a crate whose `BUILD` file declares `inspect.*` tasks starts them after every
 crate of the shard has run its tests, chosen by the task's name from the crate's `BUILD` file unless the list of tasks
 no job runs names it, a workflow starts it by name, as the release of the source navigator does with one that needs
 its build container, or it is a guard inspection: those need a container and hours, and the nightly check
 `guard-inspections` runs them. A task another job's runner cannot run stays on that list with its reason.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { CONTAINER_TEST_EXTRA_TASKS, } from './ci-push-checks-container-tests-extra-tasks.data.ts';
import { GUARD_INSPECTION_TASK_ADDRESSES, } from './ci-push-checks-guard-inspections-cases.ts';
import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
import {
  failingLinesOf,
  redReasonOf,
} from './ci-push-checks-package-tests-judge.ts';
import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { tasksTheWorkflowsName, } from './ci-push-checks-tasks-a-workflow-names.ts';
import { lintAndInspectTaskNamesOf, } from './ci-push-checks-test-tasks.ts';
import { isOnTheList, } from './ci-push-checks-test-tasks-no-job-runs.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The prefix of an inspection task's name in a `BUILD` file.
 */
const INSPECT_TASK_PREFIX = 'inspect.';

/**
 The inspection tasks the nightly container tests check runs, which this check leaves to it.
 */
const CONTAINER_TEST_INSPECTIONS: ReadonlySet<string> = new Set(CONTAINER_TEST_EXTRA_TASKS
  .map(function addressOfTask(task: { readonly address: string; },): string {
    return task.address;
  },),);

//endregion Constants

//region What a run reads and does

/**
 Finds the inspection tasks of one crate that this check runs, or none.

 @param folder - the crate folder

 @param buildText - the text of the crate's `BUILD` file

 @param isListed - whether the list of tasks no job runs names an address

 @returns the inspection task references, ordered

 @example
 ```ts
 inspectTaskAddressesOf({ folder: 'package/a/core', buildText, isListed: () => false });
 ```
 */
export function inspectTaskAddressesOf({
  folder,
  buildText,
  isListed = isOnTheList,
}: {
  readonly folder: string;
  readonly buildText: string;
  readonly isListed?: (address: string,) => boolean;
},): readonly string[] {
  /**
   The targets the `BUILD` file declares.
   */
  const targets = targetsIn(buildText,);
  return lintAndInspectTaskNamesOf({ targets, },)
    .filter(function isInspect(name: string,): boolean {
      return name.startsWith(INSPECT_TASK_PREFIX,);
    },)
    .map(function addressOf(name: string,): string {
      return `//${folder}:${name}`;
    },)
    .filter(function isNotListed(address: string,): boolean {
      return (!isListed(address,))
        && (!GUARD_INSPECTION_TASK_ADDRESSES.includes(address,))
        && (!CONTAINER_TEST_INSPECTIONS.has(address,));
    },);
}

/**
 Finds the inspection tasks of one crate that this check runs, or none.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param isListed - whether the list of tasks no job runs names an address

 @returns the inspection task references, ordered

 @example
 ```ts
 await inspectionTasksIn({ folder: 'package/a/core', cwd: process.cwd() });
 ```
 */
export async function inspectionTasksIn({
  folder,
  cwd,
  isListed = isOnTheList,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly isListed?: (address: string,) => boolean;
},): Promise<readonly string[]> {
  /**
   The tasks a workflow starts by name, in the job that has what they need.
   */
  const named = await tasksTheWorkflowsName({ cwd, },);
  return inspectTaskAddressesOf({
    folder,
    buildText: await readFile(
      join(
        cwd,
        folder,
        'BUILD',
      ),
      'utf8',
    ),
    isListed: function isLeftOut(address: string,): boolean {
      return isListed(address,) || named.has(address,);
    },
  },);
}

/**
 Runs one inspection task.
 */
export type CrateInspectionRunner = (request: {
  readonly task: string;
  readonly cwd: string;
},) => Promise<PackageTestRun>;

/**
 Runs one inspection task through Pants.

 @param task - the task reference

 @param cwd - the checkout root

 @returns the task's status and output

 @example
 ```ts
 await runInspectionTask({ task: '//package/a/core:inspect.bundle', cwd: process.cwd() });
 ```
 */
async function runInspectionTask({
  task,
  cwd,
}: {
  readonly task: string;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task, },),
    cwd,
  },);
}

//endregion What a run reads and does

//region What an inspection run answers

/**
 What became of one crate's inspection tasks.
 */
export type CrateInspectionOutcome = {
  /**
   The crate folder.
   */
  readonly folder: string;
  /**
   The inspection tasks that failed, which run them again.
   */
  readonly redTasks: readonly string[];
  /**
   Why one of them is red, or an empty string when all passed.
   */
  readonly reason: string;
  /**
   The lines of their output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   How long their runs took, in milliseconds.
   */
  readonly milliseconds: number;
};

/**
 Why one inspection run is red, in words that name it, or an empty string when it passed.

 @param run - the task's status and output

 @param task - the task reference

 @returns the reason, or an empty string

 @example
 ```ts
 inspectionRedReasonOf({ run: { status: 1, output: '' }, task: '//package/a/core:inspect.bundle' });
 ```
 */
export function inspectionRedReasonOf({
  run,
  task,
}: {
  readonly run: PackageTestRun;
  readonly task: string;
},): string {
  /**
   What the task's status and Pants say.
   */
  const reason = redReasonOf({ run, },);
  if (reason === '') return '';
  return `${task}: ${reason.replaceAll(
    'test task',
    'inspection task',
  )}`;
}

//endregion What an inspection run answers

//region Running the inspections of one shard

/**
 Runs the inspection tasks of each crate of a shard that has any, one task after another. A crate whose tests were never
 started is left to its own `not-looked-at`.

 @param folders - the shard's crate folders, in the order they ran

 @param outcomes - what became of each crate's tests

 @param cwd - the checkout root

 @param deadline - the moment after which no further inspection starts, in milliseconds since the epoch

 @param now - reads the moment

 @param tasksIn - finds a crate's inspection tasks

 @param runInspection - runs one inspection task

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each crate's inspections

 @example
 ```ts
 await testCrateInspections({ folders: ['package/a/core'], outcomes, cwd: process.cwd() });
 ```
 */
export async function testCrateInspections({
  folders,
  outcomes,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  tasksIn = inspectionTasksIn,
  runInspection = runInspectionTask,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly outcomes: readonly Pick<PackageTestOutcome, 'folder' | 'verdict'>[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly tasksIn?: (request: {
    readonly folder: string;
    readonly cwd: string;
  },) => Promise<readonly string[]>;
  readonly runInspection?: CrateInspectionRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly CrateInspectionOutcome[]> {
  /**
   The crates whose tests were never started.
   */
  const notStarted = new Set(outcomes
    .filter(function wasNotStarted(outcome,): boolean {
      return outcome.verdict === 'not-looked-at';
    },)
    .map(function folderOfOutcome(outcome,): string {
      return outcome.folder;
    },),);
  /**
   Each crate with inspection tasks, and its tasks.
   */
  const wanted: {
    readonly folder: string;
    readonly tasks: readonly string[];
  }[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the files are read one after another, in the shard's order. */
  for (const folder of folders) {
    if (notStarted.has(folder,)) continue;
    /**
     The crate's inspection tasks.
     */
    const tasks = await tasksIn({
      folder,
      cwd,
    },);
    if (tasks.length > 0) wanted.push({
      folder,
      tasks,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   What became of each crate's inspections.
   */
  const inspections: CrateInspectionOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tasks share the runner's processors, so they run one after another. */
  for (const [at, {
    folder,
    tasks,
  },] of wanted.entries()) {
    /**
     The failed tasks of this crate.
     */
    const redTasks: string[] = [];
    /**
     Their reasons.
     */
    const reasons: string[] = [];
    /**
     Their failing lines.
     */
    const failingLines: string[] = [];
    /**
     How long all its inspections took.
     */
    let milliseconds = 0;
    for (const [index, task,] of tasks.entries()) {
      if (now() >= deadline) {
        /**
         Why an inspection the leg had no time left for is red.
         */
        const reason = 'the shard\'s time ran out before its inspection started';
        printError(`::error::${task} was not looked at: ${reason}`,);
        redTasks.push(task,);
        reasons.push(`${task}: ${reason}`,);
        continue;
      }
      /**
       When this inspection started.
       */
      const startedAt = now();
      print(`::group::${folder}: ${task} (${String(index + 1,)} of ${String(tasks.length,)})`,);
      /**
       What the run left.
       */
      const run = await runInspection({
        task,
        cwd,
      },);
      print('::endgroup::',);
      /**
       How long it took.
       */
      const took = now() - startedAt;
      milliseconds += took;
      /**
       The time in seconds, for the run's line.
       */
      const seconds = (took / MILLISECONDS_PER_SECOND).toFixed(1,);
      /**
       Why the run is red, or an empty string.
       */
      const reason = inspectionRedReasonOf({
        run,
        task,
      },);
      if (reason === '') {
        print(`Passed ${task} in ${seconds} s`,);
        continue;
      }
      printError(`::error::${folder} is red: ${reason} (after ${seconds} s)`,);
      redTasks.push(task,);
      reasons.push(reason,);
      failingLines.push(...failingLinesOf({ output: run.output, },),);
    }
    inspections.push({
      folder,
      redTasks,
      reason: reasons.join('; ',),
      failingLines,
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return inspections;
}

/**
 Each crate's outcome with its inspections in it: red when any inspection is red, and every task that runs a red one
 again named.

 @param outcomes - what became of each crate's tests

 @param inspections - what became of each crate's inspection tasks

 @returns each crate's outcome

 @example
 ```ts
 withInspectionOutcomes({ outcomes: [], inspections: [] });
 ```
 */
export function withInspectionOutcomes({
  outcomes,
  inspections,
}: {
  readonly outcomes: readonly PackageTestOutcome[];
  readonly inspections: readonly CrateInspectionOutcome[];
},): readonly PackageTestOutcome[] {
  /**
   Each crate's inspections, when it has any.
   */
  const inspectionOf = new Map(inspections.map(function byFolder(inspection: CrateInspectionOutcome,): readonly [
    string,
    CrateInspectionOutcome,
  ] {
    return [
      inspection.folder,
      inspection,
    ];
  },),);
  return outcomes.map(function withInspections(outcome: PackageTestOutcome,): PackageTestOutcome {
    /**
     The crate's inspections, when it has any.
     */
    const inspection = inspectionOf.get(outcome.folder,);
    if (inspection === undefined) return outcome;
    /**
     The two times together.
     */
    const milliseconds = outcome.milliseconds + inspection.milliseconds;
    if (inspection.reason === '') return {
      ...outcome,
      milliseconds,
    };
    /**
     The inspection tasks that failed.
     */
    const { redTasks, } = inspection;
    /**
     Whether the crate's tests and all its inspections passed.
     */
    const passed = (outcome.verdict === 'passed') && (redTasks.length === 0);
    /**
     Both reasons, the crate's tests' first.
     */
    const reason = [
      outcome.reason,
      inspection.reason,
    ]
      .filter(function isSaid(words: string,): boolean {
        return words !== '';
      },)
      .join('; ',);
    return {
      folder: outcome.folder,
      verdict: passed ? 'passed' : 'failed',
      reason,
      failingLines: [
        ...outcome.failingLines,
        ...inspection.failingLines,
      ],
      redTasks: [
        ...outcome.redTasks,
        ...redTasks,
      ],
      milliseconds,
    };
  },);
}

//endregion Running the inspections of one shard
