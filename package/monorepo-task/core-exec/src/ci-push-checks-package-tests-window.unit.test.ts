/**
 Cases for the window tests the package tests check runs: how one is judged, that a shard runs it after the unit tests,
 and that the workflow gives it what it needs and keeps what a red one left.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  targetsIn,
  testPackages,
  WINDOW_BOUNDARY_PASSED_MARK,
  windowTestRedReasonOf,
  type PackageTestOutcome,
  type PackageTestRun,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One tracked file's text.

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 await textOf('BUILD');
 ```
 */
async function textOf(path: string,): Promise<string> {
  return await readFile(
    new URL(path, `file://${REPOSITORY_ROOT}`,),
    'utf8',
  );
}

/**
 A run that ended with status 0 and printed the harness's line.
 */
const PASSED_RUN: PackageTestRun = {
  status: 0,
  output: `${WINDOW_BOUNDARY_PASSED_MARK}: 2 observed state(s) matched in the nested compositor.\n`,
};

/**
 Tests one stand-in package that declares unit tests and a window test, with a stand-in for what the window test left.

 @param windowRun - what the window test task leaves

 @returns the package's outcome and the tasks run, in order

 @example
 ```ts
 await outcomeWith({ status: 0, output: '' });
 ```
 */
async function outcomeWith(windowRun: PackageTestRun,): Promise<{
  readonly outcome: PackageTestOutcome;
  readonly ran: readonly string[];
}> {
  /**
   The tasks run, in order.
   */
  const ran: string[] = [];
  /**
   What became of the package.
   */
  const [outcome,] = await testPackages({
    folders: ['package/window/app',],
    cwd: '/nowhere',
    needsOf: async function nothing() {
      return {
        ownOutput: false,
        generatedSource: false,
        dependencyFolders: [],
      };
    },
    needs: [],
    targetsOf: async function targets() {
      return targetsIn('adhoc_tool(\n    name="test.unit",\n)\nadhoc_tool(\n    name="test.wayland",\n)\n',);
    },
    runTest: async function unit({ folder, },) {
      ran.push(`//${folder}:test:unit`,);
      return {
        status: 0,
        output: '',
      };
    },
    runWindowTest: async function windowed({ step, },) {
      ran.push(step.target,);
      return windowRun;
    },
    print: function quiet() {
      // The lines go to the step's log in the job.
    },
    printError: function quiet() {
      // The lines go to the step's log in the job.
    },
  },);
  if (outcome === undefined) throw new Error('testPackages gave no outcome for the one package',);
  return {
    outcome,
    ran,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: windowTestRedReasonOf.name,
      children: [
        it({
          name: 'is red for a run that was stopped, ended with its own status, ran no target or never said it passed',
          fn: async () => {
            expect(windowTestRedReasonOf({ run: PASSED_RUN, },),).toBe('',);
            expect(windowTestRedReasonOf({
              run: {
                status: 1,
                output: '',
                stoppedAfterMilliseconds: 2_000,
              },
            },),).toBe('its window test was stopped after running for 2 s',);
            expect(windowTestRedReasonOf({
              run: {
                status: 1,
                output: PASSED_RUN.output,
              },
            },),).toBe('its window test ended with exit status 1',);
            expect(windowTestRedReasonOf({
              run: {
                status: 0,
                output: 'No codegen files/targets matched\n',
              },
            },),).toBe('its window test ran no target',);
            expect(windowTestRedReasonOf({
              run: {
                status: 0,
                output: 'Completed: Running the adhoc_tool\n',
              },
            },),).toBe('its window test printed no line that says it passed',);
          },
        },),
        it({
          name: 'looks for the words the boundary harness prints after a pass',
          fn: async () => {
            expect(await textOf('package/electron-infra/core/src/wayland-constants.ts',),)
              .toContain(`export const windowBoundaryPassedMark = '${WINDOW_BOUNDARY_PASSED_MARK}';`,);
          },
        },),
      ],
    },),
    describe({
      name: testPackages.name,
      children: [
        it({
          name: 'runs a package\'s window test after its unit tests, and passes it when both do',
          fn: async () => {
            /**
             What a green window test leaves of the package.
             */
            const {
              outcome,
              ran,
            } = await outcomeWith(PASSED_RUN,);
            expect(ran,).toStrictEqual([
              '//package/window/app:test:unit',
              '//package/window/app:test:wayland',
            ],);
            expect(outcome.verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'turns the package red by the name of its window test, with the line that says why',
          fn: async () => {
            /**
             What a window test that opened no window leaves of the package.
             */
            const { outcome, } = await outcomeWith({
              status: 1,
              output: 'Error: The app opened no window within 60000ms.\n',
            },);
            expect(outcome.verdict,).toBe('failed',);
            expect(outcome.reason,).toBe('its window test ended with exit status 1',);
            expect(outcome.redTasks,).toStrictEqual(['//package/window/app:test:wayland',],);
            expect(outcome.failingLines,).toStrictEqual(['Error: The app opened no window within 60000ms.',],);
          },
        },),
      ],
    },),
    describe({
      name: 'the package tests job',
      children: [
        it({
          name: 'installs the toolchain when a leg needs it, and uploads what a red window test left',
          fn: async () => {
            /**
             The workflow's lines from the job's name on.
             */
            const lines = (await textOf('.github/workflows/push-checks.yml',)).split('\n',);
            /**
             Those from the line after the job's name.
             */
            const fromJob = lines.slice(lines.indexOf('  package-tests:',) + 1,);
            /**
             Where the next job's name stands, two spaces in.
             */
            const end = fromJob.findIndex(function namesAJob(line: string,): boolean {
              return line.startsWith('  ',) && (!line.startsWith('   ',)) && line.endsWith(':',);
            },);
            /**
             The job alone.
             */
            const job = fromJob.slice(
              0,
              end,
            )
              .join('\n',);
            expect(end,).toBeGreaterThan(0,);
            expect(job,).toContain(`if: \${{ steps.needs.outputs.toolchain != '' }}`,);
            expect(job,).toContain(`if: \${{ steps.needs.outputs.scanner == 'yes' }}`,);
            expect(job,).toContain('run: node package/monorepo-task/core-exec/src/forbidden-strings-cli-install.ts',);
            expect(job,).toContain(`if: \${{ !cancelled() && steps.package-tests.outcome == 'failure' }}`,);
            expect(job,).toContain('path: target/window-test-evidence/',);
          },
        },),
      ],
    },),
  ],
},);
