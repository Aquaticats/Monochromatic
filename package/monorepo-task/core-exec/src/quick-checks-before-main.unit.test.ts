/**
 What the quick-checks command chooses, runs and reports, driven with stand-in checks so that no check of the repository
 runs in a unit test.

 The change and the dependency graph are stated in each case, and the program runner is a stand-in that answers the
 checks themselves, so the control cases need no checkout, no Pants and no network.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  runQuickChecks,
  rustToolchainVersionChangedOf,
  selectQuickChecks,
  workflowFolderUnitTestFiles,
  type ChangeView,
  type DependencyGraph,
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
 The workflow folder, spelled in pieces so this test file names neither folder the discovery it tests looks for.
 */
const WORKFLOW_FOLDER_TEXT = [
  '.github',
  'workflows',
].join('/',);

/**
 The composite-action folder, spelled in pieces for the same reason.
 */
const ACTIONS_FOLDER_TEXT = [
  '.github',
  'actions',
].join('/',);

/**
 A change with the given paths and neither of the two content conditions met.

 @param paths - repository-relative changed paths

 @returns the change the selection reads

 @example
 ```ts
 changeOf(['package/a/b/src/index.ts']);
 ```
 */
function changeOf(paths: readonly string[],): ChangeView {
  return {
    changedPaths: new Set(paths,),
    pathsNamingPrograms: new Set<string>(),
    rustToolchainVersionChanged: false,
    baseCommit: 'base-commit',
    headCommit: 'head-commit',
  };
}

/**
 A dependency graph with no package declaring another.

 @returns the empty graph

 @example
 ```ts
 emptyGraph();
 ```
 */
function emptyGraph(): DependencyGraph {
  return {
    folderOfName: new Map<string, string>(),
    declares: new Map<string, readonly string[]>(),
  };
}

/**
 One stand-in check whose selected action runs one program.

 @param id - the check's id

 @param reads - the path patterns that call for it

 @param program - the stand-in program its action starts

 @returns the check

 @example
 ```ts
 standInCheckOf({ id: 'a', reads: ['package/a/b/'], program: 'stand-in-program' });
 ```
 */
function standInCheckOf({
  id,
  reads,
  program,
}: {
  readonly id: string;
  readonly reads: readonly string[];
  readonly program: string;
},): QuickCheck {
  return {
    id,
    name: id,
    calledBy: {
      kind: 'changed-paths',
      reads,
      sharedInputs: [],
    },
    runs: [
      {
        kind: 'program',
        program,
        args: [],
      },
    ],
  };
}

/**
 The lock text naming one Rust version.

 @param version - the `tools.rust.version` the lock holds

 @returns the lock text

 @example
 ```ts
 toolLockOf('nightly-2026-12-29');
 ```
 */
function toolLockOf(version: string,): string {
  return JSON.stringify({ tools: { rust: { version, }, }, },);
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
          name: 'chooses a check whose folder holds a changed path',
          fn: async () => {
            const selected = selectQuickChecks({
              checks: [
                standInCheckOf({
                  id: 'in-folder',
                  reads: ['package/a/b/',],
                  program: 'stand-in-in-folder',
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              graph: emptyGraph(),
            },);
            expect(selected
              .map((check,) => check.id,),).toEqual(['in-folder',],);
          },
        },),
        it({
          name: 'chooses a check whose folder depends on a changed package',
          fn: async () => {
            const selected = selectQuickChecks({
              checks: [
                standInCheckOf({
                  id: 'depends-on-changed',
                  reads: ['package/a/b/',],
                  program: 'stand-in-dependent',
                },),
                standInCheckOf({
                  id: 'unrelated',
                  reads: ['package/x/y/',],
                  program: 'stand-in-unrelated',
                },),
              ],
              change: changeOf(['package/c/d/src/index.ts',],),
              graph: {
                folderOfName: new Map([
                  ['@example/b', 'package/a/b',],
                  ['@example/d', 'package/c/d',],
                ],),
                declares: new Map([
                  ['package/a/b', ['package/c/d',],],
                ],),
              },
            },);
            expect(selected
              .map((check,) => check.id,),).toEqual(['depends-on-changed',],);
          },
        },),
        it({
          name: 'leaves out a check none of whose patterns a changed path matches',
          fn: async () => {
            const selected = selectQuickChecks({
              checks: [
                standInCheckOf({
                  id: 'package-only',
                  reads: ['package/a/b/',],
                  program: 'stand-in-package-only',
                },),
              ],
              change: changeOf(['doc/notes.md',],),
              graph: emptyGraph(),
            },);
            expect(selected,).toEqual([],);
          },
        },),
        it({
          name: 'takes the selection of a check the push-checks catalogue already chooses by the files they touch',
          fn: async () => {
            const checks: readonly QuickCheck[] = [
              {
                id: 'lint',
                name: 'the repository linter',
                calledBy: {
                  kind: 'changed-paths',
                  catalogueCheckId: 'lint',
                },
                runs: [],
              },
            ];
            const markdown = selectQuickChecks({
              checks,
              change: changeOf(['doc/notes.md',],),
              graph: emptyGraph(),
            },);
            const typescript = selectQuickChecks({
              checks,
              change: changeOf(['package/logger/core/src/wait.ts',],),
              graph: emptyGraph(),
            },);
            expect(markdown
              .map((check,) => check.id,),).toEqual(['lint',],);
            expect(typescript,).toEqual([],);
          },
        },),
        it({
          name: 'chooses the container ledger when a changed file names podman or docker, and the Rust toolchain '
            + 'check when the lock names another Rust version',
          fn: async () => {
            const checks: readonly QuickCheck[] = [
              {
                id: 'container-start-sites',
                name: 'the container start sites ledger',
                calledBy: {
                  kind: 'changed-files-name-a-program',
                  programs: ['podman', 'docker',],
                },
                runs: [],
              },
              {
                id: 'rust-toolchain-file',
                name: 'the Dylint toolchain file',
                calledBy: { kind: 'rust-toolchain-version-changed', },
                runs: [],
              },
            ];
            const namedContainer = selectQuickChecks({
              checks,
              change: {
                ...changeOf(['package/a/b/src/run.ts',],),
                pathsNamingPrograms: new Set(['package/a/b/src/run.ts',],),
              },
              graph: emptyGraph(),
            },);
            const otherLock = selectQuickChecks({
              checks,
              change: {
                ...changeOf(['chromapm.lock.json',],),
                rustToolchainVersionChanged: true,
              },
              graph: emptyGraph(),
            },);
            expect(namedContainer
              .map((check,) => check.id,),).toEqual(['container-start-sites',],);
            expect(otherLock
              .map((check,) => check.id,),).toEqual(['rust-toolchain-file',],);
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
            const ran: string[] = [];
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  id: 'green',
                  reads: ['package/a/b/',],
                  program: 'stand-in-green',
                },),
                standInCheckOf({
                  id: 'red',
                  reads: ['package/a/b/',],
                  program: 'stand-in-red',
                },),
                standInCheckOf({
                  id: 'not-called-for',
                  reads: ['package/x/y/',],
                  program: 'stand-in-not-called-for',
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              graph: emptyGraph(),
              base: 'base-commit',
              root: '/fixture/checkout',
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                ran.push(request.program,);
                if (request.program === 'stand-in-red') {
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
            expect(results
              .results
              .map((result,) => [result.id, result.status,],),).toEqual([
                ['green', 'passed',],
                ['red', 'failed',],
                ['not-called-for', 'not-needed',],
              ],);
            expect(results.failed,).toBe(true,);
            expect(results
              .results
              .find((result,) => result.id === 'red',)?.reasons
              .join('\n',),).toContain('the line that says why the stand-in check went red',);
            expect(results
              .results
              .find((result,) => result.id === 'green',)?.reasons,).toEqual([],);
            expect(ran,).toEqual(['stand-in-green', 'stand-in-red',],);
          },
        },),
        it({
          name: 'marks a check whose program cannot start and still runs its neighbours',
          fn: async () => {
            const results = await runQuickChecks({
              checks: [
                standInCheckOf({
                  id: 'cannot-start',
                  reads: ['package/a/b/',],
                  program: 'stand-in-missing',
                },),
                standInCheckOf({
                  id: 'green',
                  reads: ['package/a/b/',],
                  program: 'stand-in-green',
                },),
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              graph: emptyGraph(),
              base: 'base-commit',
              root: '/fixture/checkout',
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                if (request.program === 'stand-in-missing') {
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
            const missing = results
              .results
              .find((result,) => result.id === 'cannot-start',);
            expect(missing?.status,).toBe('cannot-start',);
            expect(missing?.reasons
              .join('\n',),).toContain('stand-in-missing',);
            expect(missing?.reasons
              .join('\n',),).toContain('ENOENT',);
            expect(results
              .results
              .find((result,) => result.id === 'green',)?.status,).toBe('passed',);
            expect(results.failed,).toBe(true,);
          },
        },),
        it({
          name: 'passes the base commit as SINCE to a check that reads the range, and runs a unit-test action through '
            + 'the discovery program',
          fn: async () => {
            const requests: RunProgramRequest[] = [];
            const results = await runQuickChecks({
              checks: [
                {
                  id: 'reads-range',
                  name: 'reads-range',
                  calledBy: {
                    kind: 'changed-paths',
                    reads: ['package/a/b/',],
                    sharedInputs: [],
                  },
                  runs: [
                    {
                      kind: 'program',
                      program: 'stand-in-range',
                      args: [],
                      setsSince: true,
                    },
                    {
                      kind: 'unit-tests',
                      files: ['package/a/b/src/a.unit.test.ts',],
                    },
                  ],
                },
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              graph: emptyGraph(),
              base: 'base-commit',
              root: '/fixture/checkout',
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                requests.push(request,);
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            expect(results.failed,).toBe(false,);
            expect(requests[0]?.env
              .SINCE,).toBe('base-commit',);
            expect(requests[1]?.program,).toBe('node',);
            expect(requests[1]?.args,).toContain('package/monorepo-task/core-exec/src/root-unit-test-discovery.ts',);
            expect(requests[1]?.args,).toContain('package/a/b/src/a.unit.test.ts',);
          },
        },),
        it({
          name: 'builds core-exec once before a check that needs its build, and fails that check when the build fails',
          fn: async () => {
            const built: string[][] = [];
            const builtChecks = await runQuickChecks({
              checks: [
                {
                  ...standInCheckOf({
                    id: 'needs-build',
                    reads: ['package/a/b/',],
                    program: 'stand-in-needs-build',
                  },),
                  buildsCoreExecFirst: true,
                },
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              graph: emptyGraph(),
              base: 'base-commit',
              root: '/fixture/checkout',
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                built.push([
                  request.program,
                  ...request.args,
                ],);
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            expect(builtChecks.failed,).toBe(false,);
            expect(built[0],).toContain('//package/monorepo-task/core-exec:build',);

            const failedBuild = await runQuickChecks({
              checks: [
                {
                  ...standInCheckOf({
                    id: 'needs-build',
                    reads: ['package/a/b/',],
                    program: 'stand-in-needs-build',
                  },),
                  buildsCoreExecFirst: true,
                },
              ],
              change: changeOf(['package/a/b/src/index.ts',],),
              graph: emptyGraph(),
              base: 'base-commit',
              root: '/fixture/checkout',
              runProgram: async (request: RunProgramRequest,): Promise<QuickCheckProgramResult> => {
                if (request.args
                  .includes('//package/monorepo-task/core-exec:build',)) {
                  return {
                    status: FAILURE_STATUS,
                    stdout: 'the core-exec build failed\n',
                    stderr: '',
                  };
                }
                return {
                  status: SUCCESS_STATUS,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            const buildFailure = failedBuild
              .results
              .find((result,) => result.id === 'needs-build',);
            expect(buildFailure?.status,).toBe('failed',);
            expect(buildFailure?.reasons
              .join('\n',),).toContain('the core-exec build failed',);
          },
        },),
      ],
    },),

    //endregion Running and reporting the checks

    //region The helpers the command reads a change with

    describe({
      name: 'the change helpers of the quick-checks command',
      children: [
        it({
          name: 'finds every core-exec unit test that names the workflow or action folder',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-workflow-readers-',),);
            const sourceFolder = join(
              fixture.path,
              'package',
              'monorepo-task',
              'core-exec',
              'src',
            );
            await mkdir(sourceFolder, { recursive: true, },);
            await writeFile(
              join(sourceFolder, 'reads-workflows.unit.test.ts',),
              `const folder = '${WORKFLOW_FOLDER_TEXT}';\n`,
            );
            await writeFile(
              join(sourceFolder, 'reads-actions.unit.test.ts',),
              `const folder = '${ACTIONS_FOLDER_TEXT}';\n`,
            );
            await writeFile(
              join(sourceFolder, 'reads-nothing.unit.test.ts',),
              'const folder = \'package/a/b\';\n',
            );
            await writeFile(
              join(sourceFolder, 'reads-workflows.ts',),
              `const folder = '${WORKFLOW_FOLDER_TEXT}';\n`,
            );
            const found = await workflowFolderUnitTestFiles({ root: fixture.path, },);
            expect(found,).toEqual([
              'package/monorepo-task/core-exec/src/reads-actions.unit.test.ts',
              'package/monorepo-task/core-exec/src/reads-workflows.unit.test.ts',
            ],);
          },
        },),
        it({
          name: 'sees a changed Rust version in the tool lock and ignores one that stayed the same',
          fn: async () => {
            expect(rustToolchainVersionChangedOf({
              baseLockText: toolLockOf('nightly-2026-12-29',),
              headLockText: toolLockOf('nightly-2026-12-29',),
            },),).toBe(false,);
            expect(rustToolchainVersionChangedOf({
              baseLockText: toolLockOf('nightly-2026-12-29',),
              headLockText: toolLockOf('nightly-2026-12-30',),
            },),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion The helpers the command reads a change with
  ],
},);
