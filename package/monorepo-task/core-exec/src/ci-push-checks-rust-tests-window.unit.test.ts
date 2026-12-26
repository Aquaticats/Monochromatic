/**
 Cases for how the Rust tests check tests the windows of one shard's crates after their tests, and what it keeps of a red
 one, with stand-ins for cargo, Pants and the compositor.

 The output texts are captured from cargo-nextest 0.9.154 on 2026-12-24, as the cases beside these capture them.

 @module
 */

import {
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  clearTestEvidence,
  crateWindowTaskIn,
  keepWindowEvidence,
  testCrateWindows,
  WINDOW_COMPOSITOR_BUILD_TASK,
  WINDOW_EVIDENCE_FOLDER,
  WINDOW_EVIDENCE_OF_TESTS_FOLDER,
  windowRedReasonOf,
  withWindowOutcomes,
  type CrateWindowOutcome,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

//region Captured output

/**
 `cargo nextest run` of a crate of one test that passed, which ended with status 0.
 */
const PASSING = '     Summary [   0.012s] 1 test run: 1 passed, 0 skipped';

/**
 `cargo nextest run --run-ignored ignored-only` of a window test that failed, which ended with status 100.
 */
const FAILING = [
  '        FAIL [   5.014s] (1/1) monochromatic-file-manager::the_built_file_manager_ends_when_its_window_is_closed the_file_manager_ends_with_status_0_when_its_window_is_closed',
  '    thread \'the_file_manager_ends_with_status_0_when_its_window_is_closed\' panicked at src/program_in_a_headless_compositor.rs:1:1:',
  '    no window of the file manager within 60s',
  '     Summary [   5.020s] 1 test run: 0 passed, 1 failed, 0 skipped',
].join('\n',);

//endregion Captured output

//region Stand-ins

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 What one call of the stand-ins recorded, in order.
 */
type Calls = string[];

/**
 Runs the window pass of some crates with stand-ins that record each call.

 @param folders - the shard's crates

 @param windowed - the crates that declare a window test

 @param notStarted - the crates whose tests were never started

 @param red - the crates whose window test fails

 @param built - the status the compositor's build ends with

 @param late - whether the time has run out

 @param cached - whether a cached compositor passes its check

 @returns the calls, the notes and the outcomes

 @example
 ```ts
 await windowsOf({ folders: ['package/a/cli'], windowed: ['package/a/cli'] });
 ```
 */
async function windowsOf({
  folders,
  windowed,
  notStarted = [],
  red = [],
  built = 0,
  late = false,
  cached = false,
}: {
  readonly folders: readonly string[];
  readonly windowed: readonly string[];
  readonly notStarted?: readonly string[];
  readonly red?: readonly string[];
  readonly built?: number;
  readonly late?: boolean;
  readonly cached?: boolean;
},): Promise<{
  readonly calls: Calls;
  readonly notes: Calls;
  readonly printed: Calls;
  readonly windows: readonly CrateWindowOutcome[];
}> {
  await using checkout = await usingTempDirectory({ prefix: 'window-pass-', },);
  /**
   The stand-ins' calls, in order.
   */
  const calls: Calls = [];
  /**
   What the pass noted about the compositor, in order.
   */
  const notes: Calls = [];
  /**
   The lines the pass printed.
   */
  const printed: Calls = [];
  /**
   What the pass answered.
   */
  const windows = await testCrateWindows({
    folders,
    outcomes: folders.map(function outcomeOfFolder(folder: string,) {
      return {
        folder,
        verdict: notStarted.includes(folder,) ? 'not-looked-at' as const : 'passed' as const,
      };
    },),
    cwd: checkout.path,
    ...(late ? {
      deadline: 0,
      now: function afterTheDeadline(): number {
        return 1;
      },
    } : {}),
    windowTaskIn: async function taskOf({ folder, },) {
      return windowed.includes(folder,)
        ? {
          present: true,
          value: `//${folder}:test.wayland`,
        }
        : { present: false, };
    },
    fetch: async function fetched({ folder, },) {
      calls.push(`fetch ${folder}`,);
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    },
    runNeeded: async function ran({ step, },) {
      calls.push(`build ${step.target}`,);
      return {
        status: built,
        output: built === 0 ? '' : 'error: could not compile',
      };
    },
    runWindow: async function ranWindow({ task, },) {
      calls.push(`run ${task}`,);
      return red.some(function isRed(folder: string,): boolean {
        return task === `//${folder}:test.wayland`;
      },)
        ? {
          status: 100,
          output: FAILING,
        }
        : {
          status: 0,
          output: PASSING,
        };
    },
    drawing: async function drawn() {
      return ['llvmpipe',];
    },
    verifyCompositor: async function verified() {
      calls.push('verify',);
      return {
        usable: cached,
        missing: !cached,
        detail: cached ? 'monochromatic-nested-wayland-session 0.7.1' : 'no cached build is there',
      };
    },
    noteCompositor: function noted(preparation,) {
      notes.push(`built=${String(preparation.built)} from-cache=${String(preparation.fromCache)} reason=${JSON.stringify(preparation.reason)}`,);
    },
    keep: async function kept({ folder, },) {
      calls.push(`keep ${folder}`,);
    },
    clear: async function cleared() {
      calls.push('clear',);
    },
    print: function recordLine(line: string,): void {
      printed.push(line,);
    },
    printError: function recordError(line: string,): void {
      printed.push(line,);
    },
  },);
  return {
    calls,
    notes,
    printed,
    windows,
  };
}

//endregion Stand-ins

await describe({
  name: '',
  children: [
    describe({
      name: crateWindowTaskIn.name,
      children: [
        it({
          name: 'names the window test of a crate that declares one, and nothing for one that does not',
          fn: async () => {
            expect(await crateWindowTaskIn({
              folder: 'package/file-manager/app',
              cwd: REPOSITORY_ROOT,
            },),).toEqual({
              present: true,
              value: '//package/file-manager/app:test.wayland',
            },);
            expect((await crateWindowTaskIn({
              folder: 'package/jsonc-edit/core-rust',
              cwd: REPOSITORY_ROOT,
            },)).present,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: windowRedReasonOf.name,
      children: [
        it({
          name: 'is red for a run that ran no test, so a window test cannot be skipped into a pass',
          fn: async () => {
            expect(windowRedReasonOf({ run: {
              status: 0,
              output: '     Summary [   0.000s] 0 tests run: 0 passed, 3 skipped',
            }, },),).toBe('a nextest run of its test.wayland task ran no test',);
            expect(windowRedReasonOf({ run: {
              status: 100,
              output: FAILING,
            }, },),).toBe('its test.wayland task ended with exit status 100',);
          },
        },),
      ],
    },),
    describe({
      name: testCrateWindows.name,
      children: [
        it({
          name: 'builds the compositor once, then tests the window of each crate that declares one, in order',
          fn: async () => {
            /**
             What the pass did.
             */
            const { calls, printed, windows, } = await windowsOf({
              folders: [
                'package/a/cli',
                'package/b/core-rust',
                'package/c/cli',
              ],
              windowed: [
                'package/a/cli',
                'package/c/cli',
              ],
            },);
            expect(calls,).toEqual([
              'clear',
              'verify',
              'fetch package/nested-wayland-session/cli',
              `build ${WINDOW_COMPOSITOR_BUILD_TASK}`,
              'run //package/a/cli:test.wayland',
              'clear',
              'run //package/c/cli:test.wayland',
              'clear',
            ],);
            expect(printed,).toContain('llvmpipe',);
            expect(windows.map(function verdictOf(window,): string {
              return window.verdict;
            },),).toEqual([
              'passed',
              'passed',
            ],);
          },
        },),
        it({
          name: 'takes the compositor from the cache when its checked build is usable, and runs no fetch or build',
          fn: async () => {
            /**
             What the pass did.
             */
            const {
              calls,
              notes,
              printed,
              windows,
            } = await windowsOf({
              folders: ['package/a/cli',],
              windowed: ['package/a/cli',],
              cached: true,
            },);
            expect(calls,).toEqual([
              'clear',
              'verify',
              'run //package/a/cli:test.wayland',
              'clear',
            ],);
            expect(notes,).toEqual(['built=false from-cache=true reason=""',],);
            expect(printed.some(function namesTheCache(line: string,): boolean {
              return line.includes('comes from the GitHub cache',);
            },),).toBe(true,);
            expect(windows[0]?.verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'builds the compositor fresh when the leg tests the nested compositor crate itself, even when a cached build is usable',
          fn: async () => {
            /**
             What the pass did.
             */
            const {
              calls,
              notes,
              printed,
            } = await windowsOf({
              folders: [
                'package/nested-wayland-session/cli',
                'package/a/cli',
              ],
              windowed: ['package/a/cli',],
              cached: true,
            },);
            expect(calls,).toEqual([
              'clear',
              'fetch package/nested-wayland-session/cli',
              `build ${WINDOW_COMPOSITOR_BUILD_TASK}`,
              'run //package/a/cli:test.wayland',
              'clear',
            ],);
            expect(notes,).toEqual(['built=true from-cache=false reason=""',],);
            expect(printed.some(function namesTheFreshBuild(line: string,): boolean {
              return line.includes('built fresh here',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'builds nothing when no crate of the shard has a window test',
          fn: async () => {
            /**
             What the pass did.
             */
            const { calls, windows, } = await windowsOf({
              folders: ['package/b/core-rust',],
              windowed: [],
            },);
            expect(calls,).toEqual([],);
            expect(windows,).toEqual([],);
          },
        },),
        it({
          name: 'keeps what a red window test left, names it, and goes on to the next',
          fn: async () => {
            /**
             What the pass did.
             */
            const { calls, printed, windows, } = await windowsOf({
              folders: [
                'package/a/cli',
                'package/c/cli',
              ],
              windowed: [
                'package/a/cli',
                'package/c/cli',
              ],
              red: ['package/a/cli',],
            },);
            expect(calls,).toContain('keep package/a/cli',);
            expect(calls,).toContain('run //package/c/cli:test.wayland',);
            expect(windows[0]?.verdict,).toBe('failed',);
            expect(windows[0]?.failingLines[0],).toContain('FAIL [',);
            expect(printed.filter(function namesIt(line: string,): boolean {
              return line.startsWith('::error::package/a/cli is red',);
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'turns every window test red, running none, when the compositor cannot be built',
          fn: async () => {
            /**
             What the pass did.
             */
            const { calls, windows, } = await windowsOf({
              folders: [
                'package/a/cli',
                'package/c/cli',
              ],
              windowed: [
                'package/a/cli',
                'package/c/cli',
              ],
              built: 1,
            },);
            expect(calls.filter(function isARun(call: string,): boolean {
              return call.startsWith('run ',);
            },),).toEqual([],);
            expect(windows.map(function reasonOf(window,): string {
              return window.reason;
            },),).toEqual([
              'the nested compositor could not be built: its test task ended with exit status 1',
              'the nested compositor could not be built: its test task ended with exit status 1',
            ],);
          },
        },),
        it({
          name: 'leaves a crate whose tests were never started to them, and carries a window test the time ran out for',
          fn: async () => {
            /**
             The crate that was never looked at.
             */
            const skipped = await windowsOf({
              folders: ['package/a/cli',],
              windowed: ['package/a/cli',],
              notStarted: ['package/a/cli',],
            },);
            expect(skipped.windows,).toEqual([],);
            /**
             The window test there was no time left for.
             */
            const late = await windowsOf({
              folders: ['package/a/cli',],
              windowed: ['package/a/cli',],
              late: true,
            },);
            expect(late.windows[0]?.verdict,).toBe('not-looked-at',);
            expect(late.calls.filter(function isARun(call: string,): boolean {
              return call.startsWith('run ',);
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: withWindowOutcomes.name,
      children: [
        it({
          name: 'turns a crate with a red window test red, with the task that runs it again, and leaves the others',
          fn: async () => {
            /**
             The crates' tests, all green.
             */
            const tested = [
              'package/a/cli',
              'package/b/core-rust',
            ].map(function greenOutcome(folder: string,) {
              return {
                folder,
                verdict: 'passed' as const,
                reason: '',
                failingLines: [],
                redTasks: [],
                milliseconds: 1_000,
              };
            },);
            /**
             The same with the first crate's window test red.
             */
            const merged = withWindowOutcomes({
              outcomes: tested,
              windows: [
                {
                  folder: 'package/a/cli',
                  task: '//package/a/cli:test.wayland',
                  verdict: 'failed',
                  reason: 'its test.wayland task ended with exit status 100',
                  failingLines: ['no window within 60s',],
                  milliseconds: 500,
                },
              ],
            },);
            expect(merged,).toEqual([
              {
                folder: 'package/a/cli',
                verdict: 'failed',
                reason: 'its test.wayland task ended with exit status 100',
                failingLines: ['no window within 60s',],
                redTasks: ['//package/a/cli:test.wayland',],
                milliseconds: 1_500,
              },
              tested[1],
            ],);
          },
        },),
      ],
    },),
    describe({
      name: keepWindowEvidence.name,
      children: [
        it({
          name: 'puts a red task\'s output and what its tests left in a folder of the crate\'s own, and clears a green one\'s',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'window-evidence-', },);
            /**
             The stand-in checkout.
             */
            const cwd = folder.path;
            /**
             What a failed test wrote.
             */
            const left = join(
              cwd,
              WINDOW_EVIDENCE_OF_TESTS_FOLDER,
              'a-test-1',
            );
            await mkdir(
              left,
              { recursive: true, },
            );
            await writeFile(
              join(
                left,
                'program.log',
              ),
              'the program wrote this',
            );
            await keepWindowEvidence({
              folder: 'package/a/cli',
              cwd,
              output: 'what the task printed',
            },);
            /**
             The crate's own folder.
             */
            const kept = join(
              cwd,
              WINDOW_EVIDENCE_FOLDER,
              'package_a_cli',
            );
            expect(await readFile(
              join(
                kept,
                'task-output.log',
              ),
              'utf8',
            ),).toBe('what the task printed',);
            expect(await readFile(
              join(
                kept,
                'from-the-tests',
                'a-test-1',
                'program.log',
              ),
              'utf8',
            ),).toBe('the program wrote this',);
            // A second red test whose tests left nothing is kept without them.
            await keepWindowEvidence({
              folder: 'package/b/cli',
              cwd,
              output: 'nothing left',
            },);
            await mkdir(
              left,
              { recursive: true, },
            );
            await clearTestEvidence({ cwd, },);
            expect((await readdir(join(
              cwd,
              WINDOW_EVIDENCE_FOLDER,
            ),)).toSorted(),).toEqual([
              'package_a_cli',
              'package_b_cli',
            ],);
          },
        },),
      ],
    },),
  ],
},);
