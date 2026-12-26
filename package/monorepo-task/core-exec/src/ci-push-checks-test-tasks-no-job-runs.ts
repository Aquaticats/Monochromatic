/**
 The list of test, lint and inspection tasks no job runs, as the jobs read it: its shapes and whether a task is on it.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  TEST_TASKS_NO_JOB_RUNS,
  TEST_TASKS_RUN_AS_A_PROGRAM,
} from './ci-push-checks-test-tasks-no-job-runs.data.ts';

/**
 Where the list stands. It is how a tree is known to be the one the list is about, and it is left out of what a job itself
 runs: the addresses it spells are of tasks no job runs.
 */
export const TEST_TASK_LIST_PATH = 'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-no-job-runs.data.ts';

/**
 Every data file the list is spread over.
 */
export const TEST_TASK_LIST_PATHS: readonly string[] = [
  TEST_TASK_LIST_PATH,
  'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-no-job-runs-groups.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-test-tasks-run-as-program.data.ts',
];

//region Shapes

/**
 One member of a group of tasks no job runs: an address or glob, or an address with what it would need to run.
 */
export type TestTaskNoJobRun =
  | string
  | {
    /**
     The Pants address or glob over addresses.
     */
    readonly task: string;
    /**
     What the task would need to run in a job: the tools and time a record gives.
     */
    readonly needs: string;
  };

/**
 Test, lint and inspection tasks that one thing keeps out of every job.
 */
export type TestTasksNoJobRuns = {
  /**
   What keeps them out, in words a person can judge.
   */
  readonly reason: string;
  /**
   Pants addresses, as `//package/a/b:test.x`, or globs over them. A `*` does not cross a `/`, and `{a,b}` is either.
   A member of the group whose reason is that no job runs it yet also says what it would need.
   */
  readonly tasks: readonly TestTaskNoJobRun[];
};

/**
 A test task whose program a job starts without naming the task.
 */
export type TestTaskRunAsAProgram = {
  /**
   The task's Pants address.
   */
  readonly task: string;
  /**
   The repository-relative workflow, or program a job starts, that runs it.
   */
  readonly file: string;
  /**
   Text of that file where it runs the program.
   */
  readonly text: string;
};

//endregion Shapes

//region Whether a task is listed

/**
 Whether one Pants address is one a member of the list names.

 @param address - a task's Pants address

 @param member - an address, or a glob over addresses

 @returns whether the member names it

 @example
 ```ts
 isNamedBy({ address: '//package/a/b:test.mutation', member: '//package/*\/*:test.mutation*' }); // true
 ```
 */
export function isNamedBy({
  address,
  member,
}: {
  readonly address: string;
  readonly member: string;
},): boolean {
  return posix.matchesGlob(
    address,
    member,
  );
}

/**
 Whether the list names one task, so no job runs it by its name: it stands in a group, or a job runs its program.

 @param address - the task's Pants address

 @param groups - the tasks no job runs

 @param programs - the tasks a job runs as a program

 @returns whether an entry names it

 @example
 ```ts
 isListedTestTask({ address: '//package/a/b:test.wayland' }); // true
 ```
 */
export function isListedTestTask({
  address,
  groups = TEST_TASKS_NO_JOB_RUNS,
  programs = TEST_TASKS_RUN_AS_A_PROGRAM,
}: {
  readonly address: string;
  readonly groups?: readonly TestTasksNoJobRuns[];
  readonly programs?: readonly TestTaskRunAsAProgram[];
},): boolean {
  return programs.some(function isProgramOfIt(program: TestTaskRunAsAProgram,): boolean {
    return program.task === address;
  },) || groups.some(function namesIt(group: TestTasksNoJobRuns,): boolean {
    return group.tasks
      .some(function names(member: TestTaskNoJobRun,): boolean {
        return isNamedBy({
          address,
          member: typeof member === 'string' ? member : member.task,
        },);
      },);
  },);
}

/**
 Whether the repository's own list names an address, so no job runs that task by its name.

 @param address - a task's Pants address

 @returns whether it does

 @example
 ```ts
 isOnTheList('//package/a/b:test.wayland'); // true
 ```
 */
export function isOnTheList(address: string,): boolean {
  return isListedTestTask({ address, },);
}

//endregion Whether a task is listed
