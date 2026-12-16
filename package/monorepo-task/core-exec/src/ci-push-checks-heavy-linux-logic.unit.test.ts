/**
 The heavy Linux job's task loop: which checks it runs, in what order, and what a failure does to the tasks after it.

 The loop is the plan's own answer to the fast subsets. The replaced `advisory-core.yml` wrote one `task-run` line per task
 into a step, and the runner runs a Linux step that names no shell as `bash -e`, so a failing task ended the step and the
 tasks after it never started (run 46257259129,
 `doc/troubleshooting/github-actions-implicit-bash-stops-at-the-first-failure.md`). Every case here drives a stand-in task
 runner, so what is checked is the loop itself and not a copy of it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  fastSubsetTasksOf,
  outcomeLinesOf,
  runTasksInOrder,
  selectedTasksOf,
  type SubsetTask,
  type TaskOutcome,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region What the loop could run

/**
 The status one task ends with when it fails, which is what the loop reports for it.
 */
const FAILED_STATUS = 1;

/**
 The tasks the loop reads out of the catalogue once, because every case compares against them.
 */
const TASKS: readonly SubsetTask[] = fastSubsetTasksOf();

//endregion What the loop could run

await describe({
  name: 'the heavy Linux task loop',
  children: [
    //region Reading its tasks
    describe({
      name: 'its task list',
      children: [
        it({
          name: 'holds every check the catalogue marks as a fast-subset task of the heavy Linux job, and not the ledger task that ran in the quick job',
          fn: async () => {
            /**
             The checks the catalogue would hand to this loop, read from the catalogue rather than from the loop.
             */
            const expected = CHECK_CATALOGUE.filter(function isLooped(check,) {
              return (check.tier === 'heavy') && (check.job === 'heavy-linux')
                && (check.marker === 'ci-push-checks-task-v1') && (check.task !== undefined);
            },);
            expect(expected.length,).toBeGreaterThan(1,);
            expect(TASKS.map(function idOf(task: SubsetTask,): string {
              return task.id;
            },),).toStrictEqual(expected.map(function idOf(check,): string {
              return check.id;
            },),);
            expect(TASKS.map(function idOf(task: SubsetTask,): string {
              return task.id;
            },),).not.toContain('unit-container-limit-core',);
            for (const task of TASKS) expect(task.task.startsWith('//package/',),).toBe(true,);
          },
        },),
        it({
          name: 'runs only the tasks the plan selected, in the list\'s own order whatever order the plan names them in',
          fn: async () => {
            /**
             The first two tasks, which the plan selects in the other order below.
             */
            const first = TASKS[0]?.id ?? '';
            const second = TASKS[1]?.id ?? '';
            expect(selectedTasksOf({
              tasks: TASKS,
              selected: `${second} ${first}`,
            },).map(function idOf(task: SubsetTask,): string {
              return task.id;
            },),).toStrictEqual([first, second,],);
            expect(selectedTasksOf({
              tasks: TASKS,
              selected: '',
            },),).toStrictEqual([],);
            expect(selectedTasksOf({
              tasks: TASKS,
              selected: 'a-check-the-catalogue-does-not-hold',
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion Reading its tasks
    //region Running them
    describe({
      name: 'running its tasks',
      children: [
        it({
          name: 'starts every selected task after one fails, which is what the implicit bash -e of the replaced step did not',
          fn: async () => {
            /**
             The tasks the stand-in runner was given, in the order it was given them.
             */
            const called: string[] = [];
            /**
             What each task gave, in the order they ran.
             */
            const outcomes = await runTasksInOrder({
              tasks: TASKS,
              runTask: async function standIn(task: SubsetTask,): Promise<number> {
                called.push(task.task,);
                return task.task === TASKS[0]?.task ? FAILED_STATUS : 0;
              },
            },);
            expect(called,).toStrictEqual(TASKS.map(function taskOf(task: SubsetTask,): string {
              return task.task;
            },),);
            expect(outcomes.length,).toBe(TASKS.length,);
            expect(outcomes[0]?.status,).toBe(FAILED_STATUS,);
            expect(outcomes.slice(1,)
              .every(function passed(outcome: TaskOutcome,): boolean {
                return outcome.status === 0;
              },),).toBe(true,);
          },
        },),
        it({
          name: 'publishes each task\'s own outcome, so a record step and the last job read one name per task and the passing tasks are recorded even when another one failed',
          fn: async () => {
            /**
             What three tasks gave, one of them failing.
             */
            const outcomes: readonly TaskOutcome[] = [
              {
                id: 'unit-logger-core',
                task: '//package/logger/core:test:unit',
                status: 0,
              },
              {
                id: 'unit-toml-edit-core',
                task: '//package/toml-edit/core:test:unit',
                status: FAILED_STATUS,
              },
              {
                id: 'build-logger-core',
                task: '//package/logger/core:build',
                status: 0,
              },
            ];
            expect(outcomeLinesOf({ outcomes, },),).toBe(
              'unit-logger-core-outcome=success\nunit-toml-edit-core-outcome=failure\nbuild-logger-core-outcome=success\n',
            );
            expect(outcomeLinesOf({ outcomes: [], },),).toBe('',);
          },
        },),
      ],
    },),
    //endregion Running them
  ],
},);
