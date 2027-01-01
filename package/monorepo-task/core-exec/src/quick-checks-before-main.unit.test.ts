/**
 What the quick-checks command chooses, runs and reports, driven with stand-in checks so that no check of the repository
 runs in a unit test.

 @module
 */

import {
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import { join, resolve as resolvePath, } from 'node:path';
import { setImmediate, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  QUICK_CHECKS,
  runQuickChecks,
  selectQuickChecks,
  type Change,
  type QuickCheck,
  type QuickCheckProgramResult,
  type RunProgramRequest,
} from '../dist/final/node/quick-checks-testing.mjs';

//region Stand-in fixtures

/**
 Exit status of a program that succeeded.
 */
const SUCCESS_STATUS = 0;

/**
 Exit status of a program that ran and refused.
 */
const FAILURE_STATUS = 1;

/**
 Exit status the stand-in gives a program that could not be started, as a shell reports a missing command.
 */
const NOT_FOUND_STATUS = 127;

/**
 How long the overlap test waits for the second check before it calls the run stalled.
 */
const OVERLAP_DEADLINE_MILLISECONDS = 1_000;

/**
 A change with the given paths and no file text.

 @param paths - repository-relative changed paths

 @returns the change the selection reads

 @example
 ```ts
 changeOf(['package/a/b/src/index.ts']);
 ```
 */
function changeOf(paths: readonly string[],): Change {
  return {
    base: 'base-commit',
    head: 'head-commit',
    paths,
    textAt: async function noText() {
      return ['', '',];
    },
  };
}

/**
 A change whose one changed file holds the given text.

 @param text - the text of the changed file at both the base and the head

 @returns the change the selection reads

 @example
 ```ts
 changeNamingProgramOf('podman run --rm');
 ```
 */
function changeNamingProgramOf(text: string,): Change {
  return {
    ...changeOf(['package/a/b/src/run.ts',],),
    textAt: async function changedText() {
      return [text, text,];
    },
  };
}

/**
 One stand-in check whose one command runs the given words.

 @param name - the check's name

 @param reads - the path patterns that call for it

 @param command - the command words

 @returns the check

 @example
 ```ts
 standInCheckOf({ name: 'a', reads: ['package/a/b/'], command: ['node', 'stand-in'] });
 ```
 */
function standInCheckOf({
  name,
  reads,
  command,
}: {
  readonly name: string;
  readonly reads: readonly string[];
  readonly command: readonly string[];
},): QuickCheck {
  return {
    name,
    calledBy: reads,
    runs: [command,],
  };
}

//endregion Stand-in fixtures

await describe({
  name: '',
  children: [
    //region Choosing the checks a change calls for

    describe({
      name: selectQuickChecks.name,
      children: [
        it({
          name: 'chooses a check whose path pattern a changed path matches',
          fn: async () => {
            const selected = await selectQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'in-folder',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-in-folder',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
            },);
            expect(selected.map((check,) => check.name,),).toEqual(['in-folder',],);
          },
        },),
        it({
          name: 'leaves out a check none of whose path patterns a changed path matches',
          fn: async () => {
            const selected = await selectQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'package-only',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-package-only',],
                },),
              ],
              change: changeOf(['doc/notes.md',],),
            },);
            expect(selected,).toEqual([],);
          },
        },),
        it({
          name: 'chooses the container ledger when a changed file names podman or docker',
          fn: async () => {
            const podman = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeNamingProgramOf('podman run --rm',),
            },);
            const docker = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeNamingProgramOf('docker run --rm',),
            },);
            expect(
              podman.some((check,) => check.name.includes('podman or docker',),),
            ).toBe(true,);
            expect(
              docker.some((check,) => check.name.includes('podman or docker',),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'chooses the check of the programs on a rented machine only when a BUILD file asks for one it did not ask for',
          fn: async () => {
            /**
             Whether a change of one file calls for the check.
             */
            async function selected({
              path,
              before,
              after,
            }: {
              readonly path: string;
              readonly before: string;
              readonly after: string;
            },): Promise<boolean> {
              const chosen = await selectQuickChecks({
                checks: QUICK_CHECKS,
                change: {
                  base: 'base',
                  head: 'head',
                  paths: [path,],
                  textAt: async () => [before, after,],
                },
              },);
              return chosen.some(function isProgramsCheck(check,) {
                return check.name.includes('known to be on a rented machine',);
              },);
            }
            const node = 'adhoc_tool(\n    name="lint",\n    runnable="//:node",\n)';
            const oxlint = 'adhoc_tool(\n    name="lint",\n    runnable="//:oxlint",\n)';
            const path = 'package/a/core/BUILD';
            expect(await selected({ path, before: node, after: oxlint, },),).toBe(true,);
            expect(await selected({ path, before: '', after: node, },),).toBe(true,);
            expect(await selected({ path: 'BUILD', before: '', after: 'system_binary(name="rg", binary_name="rg")', },),).toBe(true,);
            expect(await selected({ path, before: `${node}\n${oxlint}`, after: node, },),).toBe(false,);
            expect(await selected({ path, before: node, after: `${node}\n# a note`, },),).toBe(false,);
            expect(await selected({ path: 'package/a/core/README.md', before: '', after: node, },),).toBe(false,);
          },
        },),
        it({
          name: 'chooses the sandbox-deps check only when the lock, the manifest or the generator changed',
          fn: async () => {
            /**
             Whether the change calls for the sandbox-deps check.
             */
            async function selected(path: string,): Promise<boolean> {
              const chosen = await selectQuickChecks({
                checks: QUICK_CHECKS,
                change: changeOf([path,],),
              },);
              return chosen.some(function isSandboxDeps(check,) {
                return check.name.includes('sandbox-deps.json against the manifest',);
              },);
            }
            /**
             Whether each of the paths that call for the check does.
             */
            const called = await Promise.all([
              'pnpm-lock.yaml',
              'sandbox-deps.json',
              'package/monorepo-task/pants-build/src/sandbox.ts',
            ].map(selected,),);
            expect(called,).toStrictEqual([true, true, true,],);
            /**
             Whether each of the paths that do not call for the check does not.
             */
            const notCalled = await Promise.all([
              'doc/notes.md',
              'pnpm-workspace.yaml',
              'package/logger/core/package.json',
            ].map(selected,),);
            expect(notCalled,).toStrictEqual([false, false, false,],);
          },
        },),
        it({
          name: 'chooses the harness-first import-order check when a package manifest or a unit test file below package/ changed',
          fn: async () => {
            const manifestAndTest = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf([
                'package/monorepo-task/core-exec/package.json',
                'package/monorepo-task/core-exec/src/oxlint-fix-until-stable.unit.test.ts',
              ],),
            },);
            const docOnly = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf(['doc/notes.md',],),
            },);
            expect(
              manifestAndTest.some((check,) => check.name.includes('loads the test harness first',),),
            ).toBe(true,);
            expect(
              docOnly.some((check,) => check.name.includes('loads the test harness first',),),
            ).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Choosing the checks a change calls for

    //region Running and reporting the checks

    describe({
      name: runQuickChecks.name,
      children: [
        it({
          name: 'reports a red check beside green ones, leaves out the check no path calls for, and fails the run',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-red-beside-green-',),);
            const ran: string[] = [];
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'green',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-green',],
                },),
                standInCheckOf({
                  name: 'red',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-red',],
                },),
                standInCheckOf({
                  name: 'not-called-for',
                  reads: ['package/x/y/',],
                  command: ['node', 'stand-in-not-called-for',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                ran.push(request.args[0] ?? '',);
                if (request.args.includes('stand-in-red',)) {
                  return {
                    status: FAILURE_STATUS,
                    stdout: '',
                    stderr: 'the line that says why the stand-in check went red\n',
                  };
                }
                return {
                  status: SUCCESS_STATUS,
                  stdout: 'stand-in green output\n',
                  stderr: '',
                };
              },
            },);
            const red = results.results.find((result,) => result.name === 'red',);
            const green = results.results.find((result,) => result.name === 'green',);
            expect(results.results.map((result,) => [result.name, result.status,],),).toEqual([
              ['green', 'passed',],
              ['red', 'failed',],
              ['not-called-for', 'not-needed',],
            ],);
            expect(results.failed,).toBe(true,);
            expect(red?.reasons.join('\n',),).toContain('the line that says why the stand-in check went red',);
            expect(red?.reasons.join('\n',),).toContain('$ node stand-in-red',);
            expect(green?.reasons,).toEqual([],);
            const outputLine = red?.reasons.find((reason,) => reason.startsWith('whole output: ',),);
            expect(outputLine,).toBeDefined();
            if (outputLine === undefined) throw new Error('the whole output path was not printed',);
            const outputPath = resolvePath(fixture.path, outputLine.slice('whole output: '.length,),);
            expect(await readFile(outputPath, 'utf8',),).toContain('the line that says why the stand-in check went red',);
            expect(ran,).toEqual(['stand-in-green', 'stand-in-red',],);
          },
        },),
        it({
          name: 'marks a check whose program cannot start and still runs its neighbours',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cannot-start-',),);
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'cannot-start',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-missing',],
                },),
                standInCheckOf({
                  name: 'green',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-green',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                if (request.args.includes('stand-in-missing',)) {
                  return {
                    status: NOT_FOUND_STATUS,
                    stdout: '',
                    stderr: '',
                    startErrorCode: 'ENOENT',
                  };
                }
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            const missing = results.results.find((result,) => result.name === 'cannot-start',);
            expect(missing?.status,).toBe('cannot-start',);
            expect(missing?.reasons.join('\n',),).toContain('ENOENT',);
            expect(missing?.reasons.join('\n',),).toContain('stand-in-missing',);
            expect(results.results.find((result,) => result.name === 'green',)?.status,).toBe('passed',);
            expect(results.failed,).toBe(true,);
          },
        },),
        it({
          name: 'starts two node checks before either ends',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-node-overlap-',),);
            const events: string[] = [];
            const firstStarted = Promise.withResolvers<void>();
            const run = runQuickChecks({
              checks: [
                standInCheckOf({
                  name: 'first',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-a',],
                },),
                standInCheckOf({
                  name: 'second',
                  reads: ['package/a/b/',],
                  command: ['node', 'stand-in-b',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                const name = request.args[0] ?? '';
                events.push(`start ${name}`,);
                if (name === 'stand-in-a') await firstStarted.promise;
                if (name === 'stand-in-b') firstStarted.resolve();
                events.push(`end ${name}`,);
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            const deadline = new Promise<never>(function deadlineOf(_resolve, reject,) {
              const timer = setTimeout(function stopWaiting() {
                reject(new Error('the first node check never saw the second start',),);
              }, OVERLAP_DEADLINE_MILLISECONDS,);
              timer.unref();
            },);
            const results = await Promise.race([run, deadline,],);
            expect(results.failed,).toBe(false,);
            expect(events.slice(0, 2,),).toEqual(['start stand-in-a', 'start stand-in-b',],);
            expect(events,).toContain('end stand-in-b',);
            expect(events,).toContain('end stand-in-a',);
          },
        },),
        it({
          name: 'runs pants commands one after another, with one build of all that the checks read first',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-pants-chain-',),);
            const events: string[] = [];
            const results = await runQuickChecks({
              checks: [
                {
                  ...standInCheckOf({
                    name: 'needs-build',
                    reads: ['package/a/b/',],
                    command: ['node', 'stand-in-needs-build',],
                  },),
                  buildsFirst: '//package/a/b:build',
                },
                {
                  ...standInCheckOf({
                    name: 'needs-another-build',
                    reads: ['package/a/b/',],
                    command: ['node', 'stand-in-needs-another-build',],
                  },),
                  buildsFirst: '//package/c/d:build',
                },
                {
                  ...standInCheckOf({
                    name: 'not-called-for',
                    reads: ['package/e/f/',],
                    command: ['node', 'stand-in-not-called-for',],
                  },),
                  buildsFirst: '//package/e/f:build',
                },
                standInCheckOf({
                  name: 'pants-one',
                  reads: ['package/a/b/',],
                  command: ['pants', 'one',],
                },),
                standInCheckOf({
                  name: 'pants-two',
                  reads: ['package/a/b/',],
                  command: ['pants', 'two',],
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              root: fixture.path,
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                const targets = request.args.filter(function isTarget(word,): boolean {
                  return word.startsWith('//',);
                },);
                const word = (targets.length > 0) ? `build of ${targets.join(' ',)}` : request.args[0] ?? '';
                events.push(`start ${word}`,);
                // A build takes longer than it takes to start every other command.
                if (targets.length > 0) await setImmediate();
                events.push(`end ${word}`,);
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            expect(results.failed,).toBe(false,);
            expect(events.slice(0, 2,),).toEqual([
              'start build of //package/a/b:build //package/c/d:build',
              'end build of //package/a/b:build //package/c/d:build',
            ],);
            expect(events,).toContain('start stand-in-needs-build',);
            expect(events,).toContain('start stand-in-needs-another-build',);
            expect(events.indexOf('end one',),).toBeLessThan(events.indexOf('start two',),);
          },
        },),
      ],
    },),

    //endregion Running and reporting the checks
  ],
},);
