/**
 Cases for running a package's small test and lint tasks in one Pants call: a green package, a red task among green ones,
 an address that matches nothing, a task kept alone, and the times read from the joint call.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  packageTasksOf,
  pantsTargetAddressOf,
  targetsIn,
  testPackages,
  type PackageTestOutcome,
  type PackageTestRun,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

//region Stand-in package and runs

/**
 A package with a unit test and three small tasks: two lint tasks and a test task.
 */
const THREE_SMALL_TASKS = [
  'adhoc_tool(\n    name="test.unit",\n)\n',
  'adhoc_tool(\n    name="lint.alpha",\n    runnable="//:node",\n    args=["src/a.ts"],\n)\n',
  'adhoc_tool(\n    name="lint.beta",\n    runnable="//:node",\n    args=["src/b.ts"],\n)\n',
  'adhoc_tool(\n    name="test.scripts",\n    runnable="//:node",\n    args=["src/c.ts"],\n)\n',
].join('',);

/**
 Needs that build nothing.
 */
const NO_NEEDS = {
  ownOutput: false,
  generatedSource: false,
  dependencyFolders: [],
} as const;

/**
 Targets of one stand-in checkout with the one package's `BUILD` text.

 @param buildText - the package's `BUILD` text

 @returns the targets reader

 @example
 ```ts
 await targetsOf(THREE_SMALL_TASKS);
 ```
 */
function targetsOf(buildText: string,): () => Promise<ReturnType<typeof targetsIn>> {
  return async function targets() {
    return targetsIn(buildText,);
  };
}

/**
 What one package test run leaves.

 @param outcome - the package's outcome

 @returns the package's outcome

 @throws when no outcome was given

 @example
 ```ts
 const outcome = onlyOutcome(outcomes);
 ```
 */
function onlyOutcome(outcomes: readonly PackageTestOutcome[],): PackageTestOutcome {
  const [outcome,] = outcomes;
  if (outcome === undefined) throw new Error('testPackages gave no outcome for the one package',);
  return outcome;
}

//endregion Stand-in package and runs

await describe({
  name: '',
  children: [
    describe({
      name: 'one Pants call for a package\'s small tasks',
      children: [
        it({
          name: 'runs the tasks together, reads each time from Pants\' completed lines and starts each task once',
          fn: async () => {
            /**
             The joint calls made.
             */
            const jointCalls: (readonly string[])[] = [];
            /**
             The single task calls made.
             */
            const singleCalls: string[] = [];
            /**
             The lines the runner printed.
             */
            const printed: string[] = [];
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/call/one',],
              cwd: '/nowhere',
              now: function frozen() {
                return 999_999;
              },
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: targetsOf(THREE_SMALL_TASKS,),
              runTest: async function unit() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function together({ tasks, },) {
                jointCalls.push(tasks,);
                return {
                  status: 0,
                  output: [
                    'Completed: Running the `adhoc_tool` at package/call/one:lint.alpha (0.3s)',
                    'Completed: Running the `adhoc_tool` at //package/call/one:lint.beta (1m 2.5s)',
                    'Completed: Running the `adhoc_tool` at package/call/one:test.scripts (1.5s)',
                  ].join('\n',),
                };
              },
              runTestTask: async function alone({ task, },) {
                singleCalls.push(task,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function print(line: string,) {
                printed.push(line,);
              },
              printError: function ignore() {},
            },),);
            expect(outcome.verdict,).toBe('passed',);
            expect(jointCalls,).toStrictEqual([
              [
                '//package/call/one:lint:alpha',
                '//package/call/one:lint:beta',
                '//package/call/one:test:scripts',
              ],
            ],);
            expect(singleCalls,).toStrictEqual([],);
            expect(printed.filter(function isTaskTime(line: string,): boolean {
              return line.startsWith('task-time ',);
            },),).toStrictEqual([
              'task-time //package/call/one:lint:alpha 300',
              'task-time //package/call/one:lint:beta 62500',
              'task-time //package/call/one:test:scripts 1500',
            ],);
          },
        },),
        it({
          name: 'passes a task whose completed line an earlier Pants call printed, so Pants may cache it out of the joint call',
          fn: async () => {
            /**
             The lines the runner printed.
             */
            const printed: string[] = [];
            /**
             The single task calls made.
             */
            const singleCalls: string[] = [];
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/call/one',],
              cwd: '/nowhere',
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: targetsOf(THREE_SMALL_TASKS,),
              runTest: async function unit() {
                return {
                  status: 0,
                  output: 'Completed: Running the `adhoc_tool` at package/call/one:test.scripts (0.7s)\n',
                };
              },
              runTestTasks: async function together() {
                return {
                  status: 0,
                  output: [
                    'Completed: Running the `adhoc_tool` at package/call/one:lint.alpha (0.3s)',
                    'Completed: Running the `adhoc_tool` at package/call/one:lint.beta (0.4s)',
                  ].join('\n',),
                };
              },
              runTestTask: async function alone({ task, },) {
                singleCalls.push(task,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function print(line: string,) {
                printed.push(line,);
              },
              printError: function ignore() {},
            },),);
            expect(outcome.verdict,).toBe('passed',);
            expect(singleCalls,).toStrictEqual([],);
            expect(printed.filter(function isTaskTime(line: string,): boolean {
              return line.startsWith('task-time ',);
            },),).toStrictEqual([
              'task-time //package/call/one:lint:alpha 300',
              'task-time //package/call/one:lint:beta 400',
              'task-time //package/call/one:test:scripts 700',
            ],);
          },
        },),
        it({
          name: 'runs each task alone when the joint call is red, so the red task is named with its own output',
          fn: async () => {
            /**
             The joint calls made.
             */
            const jointCalls: (readonly string[])[] = [];
            /**
             The single task calls made, in order.
             */
            const singleCalls: string[] = [];
            /**
             The red task.
             */
            const redTask = '//package/call/one:lint:beta';
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/call/one',],
              cwd: '/nowhere',
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: targetsOf(THREE_SMALL_TASKS,),
              runTest: async function unit() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function together({ tasks, },) {
                jointCalls.push(tasks,);
                return {
                  status: 1,
                  output: 'joint call failed\n',
                };
              },
              runTestTask: async function alone({ task, },): Promise<PackageTestRun> {
                singleCalls.push(task,);
                return task === redTask
                  ? {
                    status: 1,
                    output: ' Error: the beta lint rejected its template\n',
                  }
                  : {
                    status: 0,
                    output: '',
                  };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },),);
            expect(jointCalls,).toHaveLength(1,);
            expect(singleCalls,).toStrictEqual([
              '//package/call/one:lint:alpha',
              '//package/call/one:lint:beta',
              '//package/call/one:test:scripts',
            ],);
            expect(outcome.verdict,).toBe('failed',);
            expect(outcome.reason,).toBe(`${redTask}: its test task ended with exit status 1`,);
            expect(outcome.redTasks,).toStrictEqual([redTask,],);
            expect(outcome.failingLines,).toStrictEqual([' Error: the beta lint rejected its template',],);
          },
        },),
        it({
          name: 'stays red for a task that fails beside the others and passes alone',
          fn: async () => {
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/call/one',],
              cwd: '/nowhere',
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: targetsOf(THREE_SMALL_TASKS,),
              runTest: async function unit() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function together() {
                return {
                  status: 1,
                  output: 'ProcessExecutionFailure: Process \'the `adhoc_tool` at package/call/one:lint.beta\' failed with exit code 1.\n',
                };
              },
              runTestTask: async function alone(): Promise<PackageTestRun> {
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },),);
            expect(outcome.verdict,).toBe('failed',);
            expect(outcome.redTasks,).toStrictEqual(['//package/call/one:lint:beta',],);
            expect(outcome.reason,).toContain('passed alone',);
          },
        },),
        it({
          name: 'does not let an address that matches nothing hide behind the addresses that ran',
          fn: async () => {
            /**
             The joint calls made.
             */
            const jointCalls: (readonly string[])[] = [];
            /**
             The single task calls made.
             */
            const singleCalls: string[] = [];
            /**
             The task whose address matched nothing.
             */
            const missingTask = '//package/call/one:test:scripts';
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/call/one',],
              cwd: '/nowhere',
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: targetsOf(THREE_SMALL_TASKS,),
              runTest: async function unit() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function together({ tasks, },) {
                jointCalls.push(tasks,);
                return {
                  status: 0,
                  output: [
                    'Completed: Running the `adhoc_tool` at package/call/one:lint.alpha (0.3s)',
                    'Completed: Running the `adhoc_tool` at package/call/one:lint.beta (0.3s)',
                  ].join('\n',),
                };
              },
              runTestTask: async function alone({ task, },): Promise<PackageTestRun> {
                singleCalls.push(task,);
                return task === missingTask
                  ? {
                    status: 0,
                    output: 'No codegen files/targets matched.\n',
                  }
                  : {
                    status: 0,
                    output: '',
                  };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },),);
            expect(jointCalls,).toHaveLength(1,);
            expect(singleCalls,).toStrictEqual([
              '//package/call/one:lint:alpha',
              '//package/call/one:lint:beta',
              missingTask,
            ],);
            expect(outcome.verdict,).toBe('failed',);
            expect(outcome.reason,).toBe(`${missingTask}: its test task ran no target`,);
            expect(outcome.redTasks,).toStrictEqual([missingTask,],);
          },
        },),
        it({
          name: 'keeps a task that writes another task\'s file alone, with its reason',
          fn: async () => {
            /**
             The package's `BUILD` text with the writer and its lint reader.
             */
            const buildText = [
              'adhoc_tool(\n    name="test.unit",\n)\n',
              'adhoc_tool(\n    name="lint.cover-picker.revisit",\n    runnable="//:node",\n    args=["src/a.mjs"],\n)\n',
              'adhoc_tool(\n    name="test.scripts",\n    runnable="//:node",\n    args=["src/b.ts"],\n)\n',
              'adhoc_tool(\n    name="verify.cover-picker.revisit",\n    runnable="//:node",\n    args=["src/c.mjs"],\n)\n',
            ].join('',);
            /**
             The tasks the package declares and why one runs alone.
             */
            const tasks = packageTasksOf({
              folder: 'package/music-player/design',
              targets: targetsIn(buildText,),
              leftOutAddresses: new Set(),
              isListed: function listed() {
                return false;
              },
            },);
            expect(tasks.serialTaskReasons.get('//package/music-player/design:verify:cover-picker:revisit',),)
              .toContain('questions/cover-picker-revisit.html',);
            /**
             The joint calls made.
             */
            const jointCalls: (readonly string[])[] = [];
            /**
             The single task calls made.
             */
            const singleCalls: string[] = [];
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/music-player/design',],
              cwd: '/nowhere',
              needs: [],
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: async function targets() {
                return targetsIn(buildText,);
              },
              runTest: async function unit() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function together({ tasks: admitted, },) {
                jointCalls.push(admitted,);
                return {
                  status: 0,
                  output: admitted.map(function completed(task: string,): string {
                    return `Completed: Running the \`adhoc_tool\` at ${pantsTargetAddressOf({ task, },).slice('//'.length,)} (0.1s)`;
                  },)
                    .join('\n',),
                };
              },
              runTestTask: async function alone({ task, },) {
                singleCalls.push(task,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },),);
            expect(jointCalls,).toStrictEqual([
              [
                '//package/music-player/design:lint:cover-picker:revisit',
                '//package/music-player/design:test:scripts',
              ],
            ],);
            expect(singleCalls,).toStrictEqual(['//package/music-player/design:verify:cover-picker:revisit',],);
            expect(outcome.verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'keeps a run_shell_command task alone, since export-codegen would run nothing for it',
          fn: async () => {
            /**
             The package's `BUILD` text with a runnable task beside two codegen ones.
             */
            const buildText = [
              'adhoc_tool(\n    name="test.unit",\n)\n',
              'run_shell_command(\n    name="test.scripts",\n    command="true",\n)\n',
              'adhoc_tool(\n    name="test.alpha",\n)\n',
              'adhoc_tool(\n    name="test.beta",\n)\n',
            ].join('',);
            /**
             The tasks the package declares and why the runnable one runs alone.
             */
            const tasks = packageTasksOf({
              folder: 'package/demo/one',
              targets: targetsIn(buildText,),
              leftOutAddresses: new Set(),
              isListed: function listed() {
                return false;
              },
            },);
            expect(tasks.serialTaskReasons.get('//package/demo/one:test:scripts',),)
              .toContain('run_shell_command',);
            /**
             The joint calls made.
             */
            const jointCalls: (readonly string[])[] = [];
            /**
             The single task calls made.
             */
            const singleCalls: string[] = [];
            /**
             What became of the package.
             */
            const outcome = onlyOutcome(await testPackages({
              folders: ['package/demo/one',],
              cwd: '/nowhere',
              needsOf: async function nothing() {
                return NO_NEEDS;
              },
              targetsOf: async function targets() {
                return targetsIn(buildText,);
              },
              runTest: async function unit() {
                return {
                  status: 0,
                  output: '',
                };
              },
              runTestTasks: async function together({ tasks: admitted, },) {
                jointCalls.push(admitted,);
                return {
                  status: 0,
                  output: admitted.map(function completed(task: string,): string {
                    return `Completed: Running the \`adhoc_tool\` at ${pantsTargetAddressOf({ task, },).slice('//'.length,)} (0.2s)`;
                  },)
                    .join('\n',),
                };
              },
              runTestTask: async function alone({ task, },) {
                singleCalls.push(task,);
                return {
                  status: 0,
                  output: '',
                };
              },
              print: function ignore() {},
              printError: function ignore() {},
            },),);
            expect(jointCalls,).toStrictEqual([
              [
                '//package/demo/one:test:alpha',
                '//package/demo/one:test:beta',
              ],
            ],);
            expect(singleCalls,).toStrictEqual(['//package/demo/one:test:scripts',],);
            expect(outcome.verdict,).toBe('passed',);
          },
        },),
      ],
    },),
  ],
},);
