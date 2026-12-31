/**
 The files a job runs as the shared inputs of the checks that took all of `package/monorepo-task/` as one: the closure
 rule, the Oxlint package and the browser tests checks.

 A wrong answer of "nobody" passes a change to a job without trying the job, so each check is held here to the programs
 its job runs, in this checkout.

 @module
 */

import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { selectClosurePackages, } from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import {
  jobFilesOfRange,
  packageInputsOf,
  selectTestedPackages,
  sharedPatternsWithJobFiles,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  planOf,
  runProgram,
  selectOxlintPackages,
  type ChangedPaths,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 A commit the ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);
/**
 A program no job of these checks runs.
 */
const RELEASE_PROGRAM = 'package/monorepo-task/core-exec/src/music-player-release-selection.ts';
/**
 A program a job runs, in the invented cases.
 */
const JOB_PROGRAM = 'package/monorepo-task/core-exec/src/job-program.ts';

/**
 A range of some paths from a commit.

 @param paths - the paths

 @param start - where it starts

 @returns the range

 @example
 ```ts
 rangeOf({ paths: ['pants.toml'] });
 ```
 */
function rangeOf({
  paths,
  start = BASE,
}: {
  readonly paths: readonly string[];
  readonly start?: string;
},): ChangedPaths {
  return {
    start,
    paths: new Set(paths,),
  };
}

/**
 Whether a change of one path lints every package, with the job's files read or not.

 @param path - the changed path

 @param jobFiles - the files the job runs, when they were read

 @returns whether every package is selected

 @example
 ```ts
 lintsAll({ path: RELEASE_PROGRAM });
 ```
 */
function lintsAll({
  path,
  jobFiles,
}: {
  readonly path: string;
  readonly jobFiles?: readonly string[];
},): boolean {
  return selectOxlintPackages({
    changed: rangeOf({ paths: [path,], },),
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    redPackages: [],
    ...(jobFiles === undefined ? {} : { jobFiles, }),
  },).all;
}

/**
 Whether a change of one path checks every crate, with the job's files read or not.

 @param path - the changed path

 @param jobFiles - the files the job runs, when they were read

 @returns whether every crate is selected

 @example
 ```ts
 checksAll({ path: RELEASE_PROGRAM });
 ```
 */
function checksAll({
  path,
  jobFiles,
}: {
  readonly path: string;
  readonly jobFiles?: readonly string[];
},): boolean {
  return selectClosurePackages({
    changed: rangeOf({ paths: [path,], },),
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    cargoFolders: new Set(['package/a/core',],),
    redPackages: [],
    ...(jobFiles === undefined ? {} : { jobFiles, }),
  },).all;
}

/**
 Whether the plan of a push that changed one path starts one check's job.

 @param id - the check's id

 @param path - the changed path

 @param withReader - whether the plan is given a reader of the job's files, which names {@link JOB_PROGRAM}

 @returns whether the job starts

 @throws When the catalogue holds no such check

 @example
 ```ts
 await plannedRun({ id: 'closure-rust', path: RELEASE_PROGRAM, withReader: true });
 ```
 */
async function plannedRun({
  id,
  path,
  withReader,
}: {
  readonly id: string;
  readonly path: string;
  readonly withReader: boolean;
},): Promise<boolean> {
  const [decision,] = await planOf({
    kind: 'push-main',
    headCommit: HEAD,
    baseCommit: '',
    dayStart: '',
    checks: CHECK_CATALOGUE.filter(function isThis(candidate: PushCheck,): boolean {
      return candidate.id === id;
    },),
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    cargoFolders: new Set(['package/a/core',],),
    // Without the list, the package the changed file sits in would be linted as a changed package of its own.
    lintedFolders: new Set(['package/a/core',],),
    browserSuites: {
      tested: new Map([
        [
          'package/a/core',
          {
            folder: 'package/a/core',
            unitTestTask: '',
            typeCheckTask: '',
            testTasks: [],
            lintTasks: [],
            taskDependencyFolders: [],
            tsconfigFolders: [],
            outsideReads: [],
            namedFileReads: [],
          },
        ],
      ],),
      leftOut: new Set(),
      present: new Set(['package/a/core',],),
      sharedInputs: [],
      jobFiles: [],
    },
    recordOf: function recordOf() {
      return {
        kind: 'found',
        commit: BASE,
        state: 'state=0',
        observedAt: new Date(0,),
      };
    },
    changedPathsFrom: async function changed() {
      return rangeOf({ paths: [path,], },);
    },
    ...(withReader
      ? {
        jobFilesReaders: new Map([
          [
            id,
            async function jobFiles() {
              return [JOB_PROGRAM,];
            },
          ],
        ],),
      }
      : {}),
  },);
  if (decision === undefined) throw new Error(`the catalogue holds no ${id}`,);
  return decision.run;
}

//endregion Fixtures

//region This checkout

/**
 The root of this checkout.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One Git command run in this checkout.

 @param args - its arguments

 @returns what it wrote, without the closing line break

 @example
 ```ts
 gitOf(['rev-parse', 'HEAD']);
 ```
 */
function gitOf(args: readonly string[],): string {
  return spawnSync(
    'git',
    [...args,],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      maxBuffer: Number.MAX_SAFE_INTEGER,
    },
  ).stdout
    .trimEnd();
}

// The check chooser runs at the checkout's root, and reads a file a clean checkout holds from the disk, by its path
// from there. A test runs from its package folder, where those paths name nothing and the check chooser would read no
// package at all.
process.chdir(REPOSITORY_ROOT,);

/**
 What the check chooser reads of the commit this checkout stands at.
 */
const INPUTS = await packageInputsOf({
  commit: gitOf([
    'rev-parse',
    'HEAD',
  ],),
  runner: async function inCheckout(request,) {
    return await runProgram({
      ...request,
      args: [
        '-C',
        REPOSITORY_ROOT,
        ...request.args,
      ],
    },);
  },
  namedChecks: '',
  manifests: gitOf([
    'ls-files',
    'package/*/*/package.json',
    EXCLUDE_GAMES,
  ],)
    .split('\n',)
    .map(function manifestOf(path: string,) {
      return {
        path,
        text: readFileSync(
          join(
            REPOSITORY_ROOT,
            path,
          ),
          'utf8',
        ),
      };
    },),
},);

/**
 The files one check's job runs in this checkout.

 @param id - the check's id

 @returns the files

 @throws When the plan holds no reader for the check

 @example
 ```ts
 await jobFilesOfCheck('closure-rust');
 ```
 */
async function jobFilesOfCheck(id: string,): Promise<readonly string[]> {
  if (id === 'package-tests') return INPUTS.testablePackages.jobFiles;
  /**
   The check's reader.
   */
  const read = INPUTS.jobFilesReaders
    .get(id,);
  if (read === undefined) throw new Error(`the check chooser reads no job files for ${id}`,);
  return await read();
}

//endregion This checkout

await describe({
  name: '',
  children: [
    describe({
      name: sharedPatternsWithJobFiles.name,
      children: [
        it({
          name: 'replaces the task folder with the job\'s files in it, and leaves the inputs alone when none were read',
          fn: async () => {
            const patterns = [
              'pants.toml',
              'package/monorepo-task/',
            ];
            expect(sharedPatternsWithJobFiles({ patterns, },),).toStrictEqual(patterns,);
            expect(sharedPatternsWithJobFiles({
              patterns,
              jobFiles: [],
            },),).toStrictEqual(patterns,);
            expect(sharedPatternsWithJobFiles({
              patterns,
              jobFiles: [
                JOB_PROGRAM,
                'package/other/core/src/',
              ],
            },),).toStrictEqual([
              'pants.toml',
              JOB_PROGRAM,
            ],);
          },
        },),
      ],
    },),
    describe({
      name: jobFilesOfRange.name,
      children: [
        it({
          name: 'reads the job\'s files only for a range from a commit that changed the task folder',
          fn: async () => {
            /**
             How often the files were read.
             */
            const reads = { count: 0, };
            /**
             A reader that counts.

             @returns one file

             @example
             ```ts
             await jobFilesFrom();
             ```
             */
            async function jobFilesFrom(): Promise<readonly string[]> {
              reads.count += 1;
              return [JOB_PROGRAM,];
            }
            expect(await jobFilesOfRange({
              changed: rangeOf({ paths: ['pants.toml',], },),
              jobFilesFrom,
            },),).toStrictEqual({},);
            expect(await jobFilesOfRange({
              changed: rangeOf({
                paths: [RELEASE_PROGRAM,],
                start: 'whole-tree',
              },),
              jobFilesFrom,
            },),).toStrictEqual({},);
            expect(await jobFilesOfRange({ changed: rangeOf({ paths: [RELEASE_PROGRAM,], },), },),).toStrictEqual({},);
            expect(await jobFilesOfRange({
              changed: rangeOf({ paths: [RELEASE_PROGRAM,], },),
              jobFilesFrom,
            },),).toStrictEqual({ jobFiles: [JOB_PROGRAM,], },);
            expect(reads.count,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'each check\'s selection',
      children: [
        it({
          name: 'leaves each job\'s files to that check\'s sample, not another file of the folder',
          fn: async () => {
            expect(checksAll({
              path: JOB_PROGRAM,
              jobFiles: [JOB_PROGRAM,],
            },),).toBe(false,);
            expect(checksAll({
              path: RELEASE_PROGRAM,
              jobFiles: [JOB_PROGRAM,],
            },),).toBe(false,);
            expect(checksAll({ path: RELEASE_PROGRAM, },),).toBe(true,);
            expect(checksAll({
              path: 'BUILD',
              jobFiles: [JOB_PROGRAM,],
            },),).toBe(true,);
            expect(lintsAll({
              path: JOB_PROGRAM,
              jobFiles: [JOB_PROGRAM,],
            },),).toBe(false,);
            expect(lintsAll({
              path: RELEASE_PROGRAM,
              jobFiles: [JOB_PROGRAM,],
            },),).toBe(false,);
            expect(lintsAll({ path: RELEASE_PROGRAM, },),).toBe(true,);
            expect(lintsAll({
              path: 'BUILD',
              jobFiles: [JOB_PROGRAM,],
            },),).toBe(true,);
          },
        },),
        it({
          name: 'hands each check its own reader through the plan',
          fn: async () => {
            for (const id of [
              'closure-rust',
              'oxlint-packages',
              'browser-tests',
            ]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each check is its own case, and one at a time keeps a failure readable
              expect(await plannedRun({
                id,
                path: RELEASE_PROGRAM,
                withReader: true,
              },),).toBe(false,);
              // oxlint-disable-next-line eslint/no-await-in-loop -- the same check with a change the job runs
              expect(await plannedRun({
                id,
                path: JOB_PROGRAM,
                withReader: true,
              },),).toBe(true,);
              // oxlint-disable-next-line eslint/no-await-in-loop -- the same check without a reader
              expect(await plannedRun({
                id,
                path: RELEASE_PROGRAM,
                withReader: false,
              },),).toBe(true,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'the job files of this checkout',
      children: [
        it({
          name: 'holds the exact files the package tests job imports, not whole source folders or unrelated tests',
          fn: async () => {
            /**
             The files the package tests job runs and imports in this checkout.
             */
            const files = INPUTS.testablePackages.jobFiles;
            expect(files.some(function isFolder(path: string,): boolean {
              return path.endsWith('/',);
            },),).toBe(false,);
            expect(files,).toContain('package/monorepo-task/core-exec/src/root-unit-test-discovery.ts',);
            expect(files,).not.toContain('package/monorepo-task/core-exec/src/time-a-program-run-of-a-dsh-plugin.ts',);
            expect(files.some(function isUnitTest(path: string,): boolean {
              return path.endsWith('.unit.test.ts',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'hold each job\'s own programs, those its targets run among them, and no release program',
          fn: async () => {
            /**
             For each check, programs its job runs: by a step, by what a step imports, and by a target.
             */
            const expected: ReadonlyMap<string, readonly string[]> = new Map([
              [
                'closure-rust',
                [
                  'ci-push-checks-closure-changed.ts',
                  'ci-push-checks-closure-package-pool.ts',
                  'ci-push-checks-closure-packages.ts',
                  'ci-push-checks-closure-prepare.ts',
                  'rust-toolchain-setup.ts',
                  'repo-tools-setup.ts',
                ],
              ],
              [
                'package-tests',
                [
                  'ci-push-checks-package-tests-changed.ts',
                  'ci-push-checks-package-tests-run.ts',
                  'ci-push-checks-package-tests-prepare-runner.ts',
                ],
              ],
              [
                'oxlint-packages',
                [
                  'ci-push-checks-oxlint-changed.ts',
                  'ci-push-checks-oxlint-packages.ts',
                  'oxlint-wrapper.ts',
                  'ensure-oxlint-config.ts',
                  'pants-setup.ts',
                  'pants-command-goal-guard.ts',
                ],
              ],
              [
                'browser-tests',
                [
                  'ci-push-checks-browser-tests-changed.ts',
                  'ci-push-checks-browser-tests-task.ts',
                  'playwright-image.ts',
                  'pants-command-goal-guard.ts',
                ],
              ],
            ],);
            for (const [id, programs,] of expected) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each job is read on its own, and one at a time keeps a failure readable
              const files = await jobFilesOfCheck(id,);
              for (const program of programs) {
                expect(files,).toContain(`package/monorepo-task/core-exec/src/${program}`,);
              }
              expect(files,).not.toContain(RELEASE_PROGRAM,);
              expect(files,).not.toContain('package/monorepo-task/core-exec/src/site-publish-create-release.ts',);
              expect(files,).not.toContain('package/monorepo-task/core-exec/src/ci-push-checks-job-gate.ts',);
            }
          },
        },),
        it({
          name: 'selects the sample for a changed judging program of the four checks',
          fn: async () => {
            /**
             One judging program of each check.
             */
            const judging: ReadonlyMap<string, string> = new Map([
              [
                'closure-rust',
                'package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts',
              ],
              [
                'oxlint-packages',
                'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-changed.ts',
              ],
              [
                'browser-tests',
                'package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-changed.ts',
              ],
              [
                'package-tests',
                'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-changed.ts',
              ],
            ],);
            /**
             The read-out program of every job.
             */
            const readOut = 'package/monorepo-task/core-exec/src/ci-push-checks-job-gate.ts';
            /**
             An empty dependency graph, which a shared input does not need.
             */
            const graph = {
              folderOfName: new Map(),
              declares: new Map(),
            };
            for (const [id, program,] of judging) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- each check is its own case, and one at a time keeps a failure readable
              const jobFiles = await jobFilesOfCheck(id,);
              if (id === 'closure-rust') {
                /**
                 What a change to the judging program selects.
                 */
                const selected = selectClosurePackages({
                  changed: rangeOf({ paths: [program,], },),
                  graph,
                  cargoFolders: new Set(['package/a/core',],),
                  redPackages: [],
                  jobFiles,
                },);
                expect(selected.all,).toBe(false,);
                expect(selected.packages,).toStrictEqual(['package/a/core',],);
                expect(selected.note,).toContain(program,);
                expect(selectClosurePackages({
                  changed: rangeOf({ paths: [readOut,], },),
                  graph,
                  cargoFolders: new Set(['package/a/core',],),
                  redPackages: [],
                  jobFiles,
                },).all,).toBe(false,);
                continue;
              }
              if (id === 'oxlint-packages') {
                /**
                 What a change to the judging program selects.
                 */
                const selected = selectOxlintPackages({
                  changed: rangeOf({ paths: [program,], },),
                  graph,
                  redPackages: [],
                  jobFiles,
                  lintable: {
                    linted: INPUTS.lintedFolders,
                    present: new Set<string>(),
                    sample: INPUTS.oxlintSample,
                  },
                },);
                expect(selected.all,).toBe(false,);
                expect(selected.packages,).toContain('package/monorepo-task/core-exec',);
                expect(selected.packages.length,).toBeLessThan(INPUTS.lintedFolders.size,);
                expect(selected.note,).toContain(program,);
                expect(selectOxlintPackages({
                  changed: rangeOf({ paths: [readOut,], },),
                  graph,
                  redPackages: [],
                  jobFiles,
                },).all,).toBe(false,);
                continue;
              }
              if (id === 'browser-tests') {
                /**
                 Every way the browser job tells suites apart.
                 */
                const allWays = [...new Set([...INPUTS.browserSuites.suiteKinds?.values() ?? [],].flat(),),];
                /**
                 The suites the sample chooses from.
                 */
                const candidates = new Set(INPUTS.browserSuites.tested.keys(),);
                /**
                 What a change to the judging program selects.
                 */
                // oxlint-disable-next-line eslint/no-await-in-loop -- one suite case at a time
                const selected = await selectTestedPackages({
                  changed: rangeOf({ paths: [program,], },),
                  redPackages: [],
                  graph,
                  testable: {
                    ...INPUTS.browserSuites,
                    jobFiles,
                    sampleProfile: {
                      candidates,
                      allWays,
                      waysOf: function waysOfSuite(folder: string,): readonly string[] {
                        return INPUTS.browserSuites.suiteKinds?.get(folder,) ?? allWays;
                      },
                      runs: 'browser tests',
                    },
                  },
                  headCommit: HEAD,
                  textAt: async function noText() {
                    return '';
                  },
                  sharedInputPatterns: [],
                },);
                expect(selected.all,).toBe(false,);
                expect(selected.packages.length,).toBeLessThan(INPUTS.browserSuites.tested.size,);
                expect(selected.note,).toContain(program,);
                expect(selected.note,).toContain('browser tests',);
                // oxlint-disable-next-line eslint/no-await-in-loop -- one suite case at a time
                expect((await selectTestedPackages({
                  changed: rangeOf({ paths: [readOut,], },),
                  redPackages: [],
                  graph,
                  testable: {
                    ...INPUTS.browserSuites,
                    jobFiles,
                  },
                  headCommit: HEAD,
                  textAt: async function noText() {
                    return '';
                  },
                  sharedInputPatterns: [],
                },)).all,).toBe(false,);
                continue;
              }
              /**
               What can be tested or holds browser tests.
               */
              const testable = INPUTS.testablePackages;
              /**
               What a change to the judging program selects.
               */
              // oxlint-disable-next-line eslint/no-await-in-loop -- one package case at a time
              const selected = await selectTestedPackages({
                changed: rangeOf({ paths: [program,], },),
                redPackages: [],
                graph,
                testable,
                headCommit: HEAD,
                textAt: async function noText() {
                  return '';
                },
              },);
              expect(selected.all,).toBe(false,);
              expect(selected.packages,).toContain('package/monorepo-task/core-exec',);
              expect(selected.packages.length,).toBeLessThan(INPUTS.testablePackages.tested.size,);
              expect(selected.note,).toContain(program,);
              // oxlint-disable-next-line eslint/no-await-in-loop -- the same check with a change the job does not run
              expect((await selectTestedPackages({
                changed: rangeOf({ paths: [readOut,], },),
                redPackages: [],
                graph,
                testable,
                headCommit: HEAD,
                textAt: async function noText() {
                  return '';
                },
              },)).all,).toBe(false,);
            }
          },
        },),
      ],
    },),
  ],
},);
