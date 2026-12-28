/**
 Cases for choosing and running the inspection tasks of one shard's crates after their tests, with stand-ins for Pants,
 the clock and the terminal, and the repository's own nested Wayland session package for the choice and the list.

 @module
 */

import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  inspectionRedReasonOf,
  inspectionTasksIn,
  inspectTaskAddressesOf,
  testCrateInspections,
  withInspectionOutcomes,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

//region Stand-ins

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A planted target of a `BUILD` file.

 @param options - its name and its arguments
 */
type Planted = {
  readonly name: string;
  readonly args?: readonly string[];
};

/**
 Builds a minimal `BUILD` text with the named adhoc tool tasks.

 @param targets - each target's name and arguments

 @returns the `BUILD` text
 */
function buildFileOf(targets: readonly Planted[],): string {
  return targets.map(function blockOf({
    name,
    args = ['script.mjs',],
  }: Planted,): string {
    return [
      'adhoc_tool(',
      `    name="${name}",`,
      '    runnable="//:node",',
      `    args=${JSON.stringify(args,)},`,
      '    execution_dependencies=[":sources"],',
      ')',
    ].join('\n',);
  },).join('\n\n',);
}

/**
 The clock calls of one run, advanced by a fixed step on each read.

 @param step - milliseconds added on each read

 @returns the clock and how many times it was read
 */
function clockOf(step: number,): { now: () => number } {
  return (function start(): { now: () => number } {
    let value = 0;
    return {
      now: function read(): number {
        value += step;
        return value;
      },
    };
  })();
}

//endregion Stand-ins

await describe({
  name: '',
  children: [
    describe({
      name: inspectTaskAddressesOf.name,
      children: [
        it({
          name: 'takes every non-empty inspect task of the folder, leaves lint and test tasks out, and skips a listed one',
          fn: async () => {
            const buildText = buildFileOf([
              { name: 'test.unit', },
              { name: 'lint.style', },
              { name: 'inspect.bundle', },
              { name: 'inspect.wrapper', args: ['-e', '',], },
              { name: 'inspect.scale', },
            ],);
            expect(inspectTaskAddressesOf({
              folder: 'package/demo/cli',
              buildText,
              isListed: function listed(address: string,): boolean {
                return address === '//package/demo/cli:inspect.scale';
              },
            },),).toStrictEqual(['//package/demo/cli:inspect.bundle',],);
          },
        },),
        it({
          name: 'leaves the source navigator\'s inspections that the nightly container tests check runs out, though no list names them',
          fn: async () => {
            /**
             Those inspections beside one this check still runs.
             */
            const buildText = buildFileOf([
              { name: 'inspect.bundle', },
              { name: 'inspect.find-regex', },
              { name: 'inspect.language-lifecycle', },
            ],);
            expect(inspectTaskAddressesOf({
              folder: 'package/ide/app',
              buildText,
              isListed: function listed(): boolean {
                return false;
              },
            },),).toStrictEqual(['//package/ide/app:inspect.bundle',],);
          },
        }),
      ],
    }),
    describe({
      name: inspectionTasksIn.name,
      children: [
        it({
          name: 'chooses the runnable inspections of the nested Wayland session package, leaving the listed ones out',
          fn: async () => {
            expect(await inspectionTasksIn({
              folder: 'package/nested-wayland-session/cli',
              cwd: REPOSITORY_ROOT,
            },),).toStrictEqual([
              '//package/nested-wayland-session/cli:inspect.accent-color',
              '//package/nested-wayland-session/cli:inspect.clipboard',
              '//package/nested-wayland-session/cli:inspect.color-scheme',
              '//package/nested-wayland-session/cli:inspect.input',
              '//package/nested-wayland-session/cli:inspect.pointer-title',
              '//package/nested-wayland-session/cli:inspect.resize-callbacks',
              '//package/nested-wayland-session/cli:inspect.scale',
              '//package/nested-wayland-session/cli:inspect.stalled-parent',
            ],);
          },
        },),
        it({
          name: 'chooses the source navigator\'s three inspections that no test replaces, and none of its guard inspections',
          fn: async () => {
            /**
             The source navigator's unlisted inspections.
             */
            const tasks = await inspectionTasksIn({
              folder: 'package/ide/app',
              cwd: REPOSITORY_ROOT,
            },);
            // The nightly check runs the guard inspections: in this job every one of their 564 cases was red (run 52099016973).
            expect(tasks,).toStrictEqual([
              '//package/ide/app:inspect.find-reference',
              '//package/ide/app:inspect.layout-constraints',
              '//package/ide/app:inspect.search-accessibility',
            ],);
          },
        },),
        it({
          name: 'leaves an inspection to the workflow that starts it by name',
          fn: async () => {
            // The source navigator's release runs this one in its build container, which the Rust tests job does not have.
            expect(await inspectionTasksIn({
              folder: 'package/ide/app',
              cwd: REPOSITORY_ROOT,
            },),).not.toContain('//package/ide/app:inspect.no-software-renderer',);
          },
        },),
      ],
    }),
    describe({
      name: inspectionRedReasonOf.name,
      children: [
        it({
          name: 'names the inspection task and treats a run that ran nothing as red',
          fn: async () => {
            expect(inspectionRedReasonOf({
              task: '//package/demo/cli:inspect.bundle',
              run: {
                status: 0,
                output: 'No codegen files/targets matched',
              },
            },),).toBe(
              '//package/demo/cli:inspect.bundle: its inspection task ran no target',
            );
            expect(inspectionRedReasonOf({
              task: '//package/demo/cli:inspect.bundle',
              run: {
                status: 1,
                output: 'failed',
              },
            },),).toBe('//package/demo/cli:inspect.bundle: its inspection task ended with exit status 1');
          },
        },),
      ],
    }),
    describe({
      name: testCrateInspections.name,
      children: [
        it({
          name: 'runs each inspection of each crate in order, prints each pass with its time, and adds the times up',
          fn: async () => {
            const calls: string[] = [];
            const printed: string[] = [];
            const result = await testCrateInspections({
              folders: ['package/a/cli', 'package/b/core-rust',],
              outcomes: [
                { folder: 'package/a/cli', verdict: 'passed', },
                { folder: 'package/b/core-rust', verdict: 'passed', },
              ],
              cwd: REPOSITORY_ROOT,
              tasksIn: async function tasks({ folder, }: { readonly folder: string; }): Promise<readonly string[]> {
                return folder === 'package/a/cli'
                  ? ['//package/a/cli:inspect.first', '//package/a/cli:inspect.second',]
                  : [];
              },
              runInspection: async function run({ task, }: { readonly task: string; }): Promise<{
                status: number;
                output: string;
              }> {
                calls.push(task,);
                return { status: 0, output: 'ok', };
              },
              now: clockOf(250,).now,
              deadline: 10_000,
              print: function lines(line: string,): void {
                printed.push(line,);
              },
              printError: function errors(): void {},
            },);
            expect(calls,).toEqual(['//package/a/cli:inspect.first', '//package/a/cli:inspect.second',],);
            expect(printed.filter(function passed(line: string,): boolean {
              return line.startsWith('Passed ',);
            },),).toEqual([
              'Passed //package/a/cli:inspect.first in 0.3 s',
              'Passed //package/a/cli:inspect.second in 0.3 s',
            ],);
            expect(result,).toEqual([{
              folder: 'package/a/cli',
              redTasks: [],
              reason: '',
              failingLines: [],
              milliseconds: 500,
            },],);
          },
        },),
        it({
          name: 'keeps a red inspection with its failing line, goes on to the next, and leaves crates not started alone',
          fn: async () => {
            const calls: string[] = [];
            const printed: string[] = [];
            const result = await testCrateInspections({
              folders: ['package/a/cli', 'package/b/cli', 'package/c/cli',],
              outcomes: [
                { folder: 'package/a/cli', verdict: 'passed', },
                { folder: 'package/b/cli', verdict: 'not-looked-at', },
                { folder: 'package/c/cli', verdict: 'failed', },
              ],
              cwd: REPOSITORY_ROOT,
              tasksIn: async function tasks({ folder, }: { readonly folder: string; }): Promise<readonly string[]> {
                return folder === 'package/a/cli'
                  ? ['//package/a/cli:inspect.first', '//package/a/cli:inspect.second',]
                  : ['//package/c/cli:inspect.other',];
              },
              runInspection: async function run({ task, }: { readonly task: string; }): Promise<{
                status: number;
                output: string;
              }> {
                calls.push(task,);
                return task.endsWith('first',)
                  ? {
                    status: 1,
                    output: 'first failed\n AssertionError: expected 1',
                  }
                  : {
                    status: 0,
                    output: 'ok',
                  };
              },
              now: clockOf(10,).now,
              deadline: 10_000,
              print: function lines(line: string,): void {
                printed.push(line,);
              },
              printError: function errors(line: string,): void {
                printed.push(line,);
              },
            },);
            expect(calls,).toEqual([
              '//package/a/cli:inspect.first',
              '//package/a/cli:inspect.second',
              '//package/c/cli:inspect.other',
            ],);
            expect(printed.filter(function red(line: string,): boolean {
              return line.startsWith('::error::');
            },),).toEqual([
              '::error::package/a/cli is red: //package/a/cli:inspect.first: its inspection task ended with exit status 1 (after 0.0 s)',
            ],);
            expect(result,).toEqual([
              {
                folder: 'package/a/cli',
                redTasks: ['//package/a/cli:inspect.first',],
                reason: '//package/a/cli:inspect.first: its inspection task ended with exit status 1',
                failingLines: [' AssertionError: expected 1',],
                milliseconds: 20,
              },
              {
                folder: 'package/c/cli',
                redTasks: [],
                reason: '',
                failingLines: [],
                milliseconds: 10,
              },
            ],);
          },
        },),
        it({
          name: 'turns the inspections it had no time left for red without running them',
          fn: async () => {
            const calls: string[] = [];
            const result = await testCrateInspections({
              folders: ['package/a/cli',],
              outcomes: [{ folder: 'package/a/cli', verdict: 'passed', },],
              cwd: REPOSITORY_ROOT,
              tasksIn: async function tasks(): Promise<readonly string[]> {
                return ['//package/a/cli:inspect.first', '//package/a/cli:inspect.second',];
              },
              runInspection: async function run({ task, }: { readonly task: string; }): Promise<{
                status: number;
                output: string;
              }> {
                calls.push(task,);
                return { status: 0, output: 'ok', };
              },
              now: function read(): number {
                return 11_000;
              },
              deadline: 10_000,
              print: function lines(): void {},
              printError: function errors(): void {},
            },);
            expect(calls,).toEqual([],);
            expect(result,).toEqual([{
              folder: 'package/a/cli',
              redTasks: [
                '//package/a/cli:inspect.first',
                '//package/a/cli:inspect.second',
              ],
              reason: [
                '//package/a/cli:inspect.first: the shard\'s time ran out before its inspection started',
                '//package/a/cli:inspect.second: the shard\'s time ran out before its inspection started',
              ].join('; ',),
              failingLines: [],
              milliseconds: 0,
            },],);
          },
        },),
      ],
    }),
    describe({
      name: withInspectionOutcomes.name,
      children: [
        it({
          name: 'turns a crate with a red inspection red, names the inspection task, adds its time, and leaves a green crate',
          fn: async () => {
            const tested = [
              {
                folder: 'package/a/cli',
                verdict: 'passed' as const,
                reason: '',
                failingLines: [],
                redTasks: [],
                milliseconds: 1_000,
              },
              {
                folder: 'package/b/cli',
                verdict: 'passed' as const,
                reason: '',
                failingLines: [],
                redTasks: [],
                milliseconds: 2_000,
              },
            ];
            expect(withInspectionOutcomes({
              outcomes: tested,
              inspections: [
                {
                  folder: 'package/a/cli',
                  redTasks: ['//package/a/cli:inspect.first',],
                  reason: '//package/a/cli:inspect.first: its inspection task ended with exit status 1',
                  failingLines: [' AssertionError: expected 1',],
                  milliseconds: 500,
                },
                {
                  folder: 'package/b/cli',
                  redTasks: [],
                  reason: '',
                  failingLines: [],
                  milliseconds: 250,
                },
              ],
            },),).toEqual([
              {
                folder: 'package/a/cli',
                verdict: 'failed',
                reason: '//package/a/cli:inspect.first: its inspection task ended with exit status 1',
                failingLines: [' AssertionError: expected 1',],
                redTasks: ['//package/a/cli:inspect.first',],
                milliseconds: 1_500,
              },
              {
                folder: 'package/b/cli',
                verdict: 'passed',
                reason: '',
                failingLines: [],
                redTasks: [],
                milliseconds: 2_250,
              },
            ],);
          },
        },),
      ],
    }),
  ],
});
