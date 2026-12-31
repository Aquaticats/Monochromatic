/**
 The files a job runs as the shared inputs of the checks that took all of `package/monorepo-task/` as one: the closure
 rule, the Oxlint package and the browser tests checks, and the fixed checks that run one task each.

 A wrong answer of "nobody" passes a change to a job without trying the job, so each check is held here to the programs
 its job runs, in this checkout.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { EXCLUDE_GAMES, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';

import { selectClosurePackages, } from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import { importedSpecifiers, } from '../dist/final/node/testing.mjs';
import {
  actionFilesUsedBy,
  fixedCheckJobFilesReadersOf,
  jobFilesOfRange,
  jobTextOf,
  packageInputsOf,
  programsNamedIn,
  programsStartedBy,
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
 An action a job uses, in the invented cases.
 */
const USED_ACTION = '.github/actions/used-by-the-job/action.yml';
/**
 The check catalogue, which changes what is selected and not what a job does.
 */
const CATALOGUE_DATA = 'package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts';

/**
 A source without the names of the files it imports only types from, which stand in quotes like the name of a program that
 is started.

 @param source - the source

 @returns the source without the lines that hold such a name

 @example
 ```ts
 withoutImportsOfTypes("import type { A, } from './a.ts';\nrun();"); // 'run();'
 ```
 */
function withoutImportsOfTypes(source: string,): string {
  /**
   How each line ends that closes an import of types.
   */
  const endings = importedSpecifiers({ sourceText: source, },)
    .filter(function isOfTypes({ typeOnly, },): boolean {
      return typeOnly;
    },)
    .map(function endingOf({ specifier, },): string {
      return `from '${specifier}';`;
    },);
  return source.split('\n',)
    .filter(function namesNoTypes(line,): boolean {
      return !endings.some(function endsLine(ending,): boolean {
        return line.endsWith(ending,);
      },);
    },)
    .join('\n',);
}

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
        fixedJobFilesReaders: new Map([
          [
            id,
            async function jobFilesOfFixedCheck() {
              return [
                JOB_PROGRAM,
                USED_ACTION,
                CATALOGUE_DATA,
              ];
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

/**
 Every program of the task folder's source folder in this checkout.
 */
const TRACKED_PROGRAMS: readonly string[] = gitOf([
  'ls-files',
  ':(glob)package/monorepo-task/core-exec/src/*.ts',
],)
  .split('\n',);

/**
 The text of the target a task starts.

 @param task - the task as the catalogue names it

 @returns the target's declaration in its `BUILD` file

 @throws When the file declares no such target, which would leave the case below nothing to find

 @example
 ```ts
 targetTextOf('//package/logger/core.fuzz:test:unit');
 ```
 */
function targetTextOf(task: string,): string {
  /**
   The package folder and the parts of the task's name.
   */
  const [folder = '', ...name] = task.slice('//'.length,)
    .split(':',);
  /**
   The declaration that carries the target's name.
   */
  const declaration = readFileSync(
    join(
      folder,
      'BUILD',
    ),
    'utf8',
  )
    .split('\n)\n',)
    .find(function isNamed(text: string,): boolean {
      return text.includes(`name="${name.join('.',)}"`,);
    },);
  if (declaration === undefined) throw new Error(`${folder}/BUILD declares no target for ${task}`,);
  return declaration;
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
    describe({
      name: fixedCheckJobFilesReadersOf.name,
      children: [
        ...[
          'build-monochromatic-lint',
          'cargo-shadow-suite',
          'env-local-json-host',
          'fs-id-linux',
          'logger-fuzz',
        ].map(function startsOnlyForItsJob(id: string,) {
          return it({
            name: `starts ${id} for a shared file its job uses, and for no file of another job`,
            fn: async () => {
              /**
               Each changed path, and whether it starts the check when its job's files are read.
               */
              const cases: readonly (readonly [
                string,
                boolean,
              ])[] = [
                [JOB_PROGRAM, true,],
                [USED_ACTION, true,],
                [`${dirname(USED_ACTION,)}/a-file-beside-the-action.ts`, true,],
                ['.github/workflows/push-checks.yml', true,],
                ['chromapm.lock.json', true,],
                [RELEASE_PROGRAM, false,],
                [CATALOGUE_DATA, false,],
                ['.github/workflows/cargo-publish.yml', false,],
                ['.github/actions/music-player-notices/action.yml', false,],
              ];
              for (const [path, starts,] of cases) {
                // oxlint-disable-next-line eslint/no-await-in-loop -- one case at a time keeps a failure readable
                expect({ path, starts: await plannedRun({ id, path, withReader: true, },), },).toStrictEqual({ path, starts, },);
                // oxlint-disable-next-line eslint/no-await-in-loop -- the same case without a reader, where every shared file counts
                expect({ path, starts: await plannedRun({ id, path, withReader: false, },), },).toStrictEqual({ path, starts: true, },);
              }
            },
          },);
        },),
        it({
          name: 'reads the job\'s files for a check the daily run starts anyway, and for no check of a Mac, of Windows, of every push or with inputs of its own',
          fn: async () => {
            for (const id of ['logger-fuzz', 'cargo-shadow-suite', 'lint-skills',])
              expect({ id, read: INPUTS.fixedJobFilesReaders.has(id,), },).toStrictEqual({ id, read: true, },);
            for (const id of ['fs-id-macos', 'fs-id-windows', 'package-test-kinds', 'music-player-android-app',])
              expect({ id, read: INPUTS.fixedJobFilesReaders.has(id,), },).toStrictEqual({ id, read: false, },);
          },
        },),
        it({
          name: 'finds, in this checkout, every program the steps of each job start and every program the targets of its task name',
          fn: async () => {
            /**
             The checks read this way.
             */
            const checks = CHECK_CATALOGUE.filter(function isRead(check: PushCheck,): boolean {
              return INPUTS.fixedJobFilesReaders
                .has(check.id,);
            },);
            expect(checks.length,).toBeGreaterThan(0,);
            /**
             The workflow every job stands in.
             */
            const workflowText = readFileSync(
              '.github/workflows/push-checks.yml',
              'utf8',
            );
            for (const check of checks) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one check at a time keeps a failure readable
              const files = await INPUTS.fixedJobFilesReaders
                .get(check.id,)
                ?.() ?? [];
              /**
               What the job's own lines start and use.
               */
              const jobText = jobTextOf({
                workflowText,
                job: check.job,
              },);
              /**
               The files that have to count.
               */
              const needed = [
                ...programsStartedBy(jobText,),
                ...actionFilesUsedBy(jobText,),
                ...(check.task === undefined ? [] : programsNamedIn({
                  text: targetTextOf(check.task,),
                  quotedOnly: false,
                  paths: new Set(TRACKED_PROGRAMS,),
                },)),
              ];
              expect(needed.length,).toBeGreaterThan(0,);
              expect({
                id: check.id,
                missed: needed.filter(function isMissed(path: string,): boolean {
                  return !files.includes(path,);
                },),
              },).toStrictEqual({
                id: check.id,
                missed: [],
              },);
              expect(files,).not
                .toContain('.github/workflows/cargo-publish.yml',);
              // Were every program loaded by each job, reading them would narrow nothing.
              expect(files.filter(function isProgram(path: string,): boolean {
                return TRACKED_PROGRAMS.includes(path,);
              },).length,).toBeLessThan(TRACKED_PROGRAMS.length,);
            }
          },
        },),
        it({
          name: 'starts the linter build and the cargo-shadow suite for no list of the steps of other jobs',
          fn: async () => {
            // One import of a type led from these jobs' program to 83 files of the check chooser, this list among them, and
            // each change of it started both on 2026-12-31 (runs 53016800567 and 53024264411).
            for (const id of ['build-monochromatic-lint', 'cargo-shadow-suite',]) {
              /**
               What the check's job runs.
               */
              // oxlint-disable-next-line eslint/no-await-in-loop -- one check at a time keeps a failure readable
              const files = await INPUTS.fixedJobFilesReaders
                .get(id,)
                ?.() ?? [];
              expect(files.length,).toBeGreaterThan(0,);
              expect(files,).not
                .toContain('package/monorepo-task/core-exec/src/ci-push-checks-job-step-judgements.data.ts',);
            }
          },
        },),
        it({
          name: 'misses no program a job starts by its name alone, and no action another action uses',
          fn: async () => {
            /**
             The programs these jobs load that name another one without starting it, with what the name is for.
             */
            const namesOnly: Readonly<Record<string, string>> = {
              'ci-push-checks-container-tests-selection.ts': 'the inputs of the container tests',
              'ci-push-checks-fuzz-selection.ts': 'the inputs of the fuzz runs',
              'ci-push-checks-guard-inspections-cases.ts': 'the inputs of the guard inspections',
              'ci-push-checks-oxlint-program.ts': 'the end of a command that runs the linter',
              'ci-push-checks-package-type-checks.ts': 'the end of a command that runs the compiler',
              'ci-push-checks-repeat-commands.ts': 'the commands a red job prints for repeating it by hand',
              'ci-push-checks-rust-tests-check.ts': 'the inputs of the Rust tests',
              'ci-push-checks-windows-crate-tests-job-inputs.ts': 'the inputs of a job on Windows',
              'expensive-unit-test-files.ts': 'tests of the task folder, all of which their check reads',
              'package-test-kinds-quick-checks.ts': 'a test that runs at every push',
              'package-test-kinds-wide-repository-reads.ts': 'the tests that read the whole repository',
            };
            /**
             Every file one of the jobs loads.
             */
            const loaded = new Set((await Promise.all([...INPUTS.fixedJobFilesReaders
              .values(),].map(async function filesOf(read,): Promise<readonly string[]> {
                return await read();
              },),)).flat(),);
            /**
             The programs that name one none of the jobs loads.
             */
            const naming = [...loaded,].filter(function isProgram(path: string,): boolean {
              return TRACKED_PROGRAMS.includes(path,) && (!path.endsWith('.data.ts',)) && (!path.includes('.unit.test.',));
            },)
              .filter(function namesAnother(path: string,): boolean {
                return programsNamedIn({
                  text: withoutImportsOfTypes(readFileSync(
                    path,
                    'utf8',
                  ),),
                  quotedOnly: true,
                  paths: new Set(TRACKED_PROGRAMS,),
                },)
                  .some(function isMissed(named: string,): boolean {
                    return !loaded.has(named,);
                  },);
              },)
              .map(function nameOf(path: string,): string {
                return basename(path,);
              },);
            expect(naming.filter(function isUnknown(name: string,): boolean {
              return namesOnly[name] === undefined;
            },),).toStrictEqual([],);
            expect([...loaded,].filter(function usesAnother(path: string,): boolean {
              return path.endsWith('/action.yml',) && (actionFilesUsedBy(readFileSync(
                path,
                'utf8',
              ),).length > 0);
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'counts a program named in a string and none that a comment names in backticks',
          fn: async () => {
            const paths = new Set([
              JOB_PROGRAM,
              RELEASE_PROGRAM,
            ],);
            const text = `/** See \`${basename(RELEASE_PROGRAM,)}\`. */\nrun('./${basename(JOB_PROGRAM,)}',);`;
            expect(programsNamedIn({ text, quotedOnly: true, paths, },),).toStrictEqual([JOB_PROGRAM,],);
            expect(programsNamedIn({ text, quotedOnly: false, paths, },).toSorted(),).toStrictEqual([
              JOB_PROGRAM,
              RELEASE_PROGRAM,
            ].toSorted(),);
          },
        },),
      ],
    },),
  ],
},);
