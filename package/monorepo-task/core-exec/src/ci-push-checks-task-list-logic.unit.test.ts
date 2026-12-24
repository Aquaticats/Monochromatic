/**
 One check whose work is several Pants tasks, run as one step: the task lines, and what a failure does to the lines after
 it.

 `logger-fuzz`, `toml-edit-fuzz`, `git-policy-cli-fuzz`, the semantic bridge's three host tasks and the env-local-json host
 job's eight tasks are each one check and one record, so each runs as one step. The runner runs a Linux step that names no
 shell as `bash -e`, which stops at the first failing line, so the list is a program: every line starts, and the step ends
 with status 1 once they have all run.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';
import { environmentAFixtureChildMayInherit, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  runCheckTasks,
  taskLinesOf,
  wordsOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

/**
 The status a task ends with when it carried its work through.
 */
const OK_STATUS = 0;

/**
 The status a task ends with when it failed.
 */
const FAILED_STATUS = 1;

/**
 The line that names one task and the arguments it takes, which a caller writes in the workflow's `TASKS` variable.
 */
const FUZZ_LINE = '//package/logger/core.fuzz:fuzz -- --budget 3000';

//endregion The words the fixtures use

await describe({
  name: 'a check whose step runs several tasks',
  children: [
    //region Reading the lines
    describe({
      name: wordsOf.name,
      children: [
        it({
          name: 'splits one line into the words the workflow gives, so a task keeps the arguments it names',
          fn: async () => {
            expect(wordsOf({ line: FUZZ_LINE, },),).toStrictEqual([
              '//package/logger/core.fuzz:fuzz',
              '--',
              '--budget',
              '3000',
            ],);
            expect(wordsOf({ line: '  //package/logger/core:build  ', },),).toStrictEqual(['//package/logger/core:build',],);
            expect(wordsOf({ line: '', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: taskLinesOf.name,
      children: [
        it({
          name: 'reads one task per line of the variable, in the order the workflow writes them, and leaves blank lines out',
          fn: async () => {
            expect(taskLinesOf({ text: 'a\n\nb --flag 3\n', },),).toStrictEqual([
              ['a',],
              ['b', '--flag', '3',],
            ],);
            expect(taskLinesOf({ text: '', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion Reading the lines
    //region Running the lines
    describe({
      name: runCheckTasks.name,
      children: [
        it({
          name: 'starts every task after one fails, and answers a status for each in the order they ran',
          fn: async () => {
            /**
             The tasks the stand-in runner was given, in the order it was given them.
             */
            const called: (readonly string[])[] = [];
            /**
             What each task gave, in the order they ran.
             */
            const statuses = await runCheckTasks({
              tasks: taskLinesOf({ text: 'a\nb\nc\n', },),
              cwd: '/checkout',
              runOneTask: async function standIn(request,) {
                called.push(request.words,);
                expect(request.cwd,).toBe('/checkout',);
                return request.words[0] === 'b' ? FAILED_STATUS : OK_STATUS;
              },
            },);
            expect(called,).toStrictEqual([
              ['a',],
              ['b',],
              ['c',],
            ],);
            expect(statuses,).toStrictEqual([
              OK_STATUS,
              FAILED_STATUS,
              OK_STATUS,
            ],);
          },
        },),
        it({
          name: 'answers no status at all for a check the workflow gave no task',
          fn: async () => {
            expect(await runCheckTasks({
              tasks: [],
              cwd: '/checkout',
              runOneTask: async function never() {
                throw new Error('no task may start when the list is empty',);
              },
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion Running the lines
    //region The step's program
    describe({
      name: 'the step program',
      children: ['', '\n   \n',].map(function failsWithoutATask(tasks,) {
        return it({
          name: `fails a step whose TASKS is ${JSON.stringify(tasks,)}, which would otherwise pass having run nothing`,
          fn: async () => {
            /**
             The step program, run as the workflow starts it, with no task in its variable.
             */
            const done = spawnSync(
              process.execPath,
              [join(import.meta.dirname, 'ci-push-checks-check-tasks.ts',),],
              {
                encoding: 'utf8',
                env: {
                  ...environmentAFixtureChildMayInherit(),
                  TASKS: tasks,
                },
              },
            );
            expect(done.status,).toBe(FAILED_STATUS,);
            expect(done.stderr,).toContain('TASKS names no task',);
          },
        },);
      },),
    },),
    //endregion The step's program
  ],
},);
