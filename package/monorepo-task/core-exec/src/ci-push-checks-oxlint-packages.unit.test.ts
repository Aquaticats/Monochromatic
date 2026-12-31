/**
 Controls for the push check that lints each package the check chooser selected with Oxlint: which paths select it,
 which packages a range maps to, how Oxlint's answer is read, and what each run records as red.

 The plan and the workflow pins are beside this file; every call here is given its stand-in Git and task runner, so no
 case needs a checkout or a linter.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  changedTypeScriptFiles,
  CHECK_CATALOGUE,
  coverageOf,
  type DependencyGraph,
  isCleanOxlintRun,
  OxlintSelectionError,
  oxlintChangedPackages,
  packagesOfTypeScriptFiles,
  parseOxlintFindings,
  pathsOfListing,
  TYPESCRIPT_PATHSPECS,
  type OxlintProgramAnswer,
  type OxlintProgramRunner,
  type OxlintTaskRunner,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures: commits, paths, and stand-ins

/**
 A commit name the fixtures compare against.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 The status a program ends with when it carried its work through.
 */
const OK_STATUS = 0;

/**
 The status a program ends with when it failed.
 */
const FAILED_STATUS = 1;

/**
 The status `git` ends with when it refuses the comparison.
 */
const GIT_FAILURE_STATUS = 128;

/**
 One package directory used by the known-red cases.
 */
const RED_PACKAGE = 'package/red/core';

/**
 A graph with no declarations, which the selection cases do not need: every path they ask about is one the check names
 itself.
 */
const NO_DECLARATIONS: DependencyGraph = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, readonly string[]>(),
};

/**
 The Oxlint package check the catalogue declares.
 */
function oxlintCheck(): PushCheck {
  for (const check of CHECK_CATALOGUE) {
    if (check.id === 'oxlint-packages') return check;
  }
  throw new Error('the catalogue holds no oxlint-packages check',);
}

/**
 Whether the Oxlint package check reads one changed path.

 @param path - the repository-relative path

 @returns whether the path selects the check

 @example
 ```ts
 selectsPath('package/logger/core/src/wait.ts'); // true
 ```
 */
function selectsPath(path: string,): boolean {
  return coverageOf({
    check: oxlintCheck(),
    changed: {
      start: SINCE_COMMIT,
      paths: new Set([path,],),
    },
    graph: NO_DECLARATIONS,
  },).changeCount > 0;
}

/**
 A stand-in Git that records what it was asked and answers one listing.

 @param listing - the NUL-terminated listing it answers with

 @param status - the status it ends with

 @returns the runner and the requests it recorded

 @example
 ```ts
 const { run, requests } = recordingGit({ listing: 'a.ts\0', });
 ```
 */
function recordingGit({
  listing,
  status = OK_STATUS,
}: {
  readonly listing: string;
  readonly status?: number;
},): {
  readonly run: OxlintProgramRunner;
  readonly requests: readonly {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd: string
  }[]
} {
  /**
   The requests in the order the check made them.
   */
  const requests: {
    readonly file: string;
    readonly args: readonly string[];
    readonly cwd: string
  }[] = [];
  return {
    requests,
    run: async function answer(request,): Promise<OxlintProgramAnswer> {
      requests.push(request,);
      return {
        status,
        stdout: status === OK_STATUS ? listing : '',
      };
    },
  };
}

/**
 One package task run, as a case scripts it.

 The output is built the way Oxlint prints its closing summary, with singular nouns when a count is one.
 */
function oxlintOutput({
  warnings,
  errors,
}: {
  readonly warnings: number;
  readonly errors: number;
},): string {
  /**
   The warning noun Oxlint prints for this count.
   */
  const warningWord = warnings === 1 ? 'warning' : 'warnings';
  /**
   The error noun Oxlint prints for this count.
   */
  const errorWord = errors === 1 ? 'error' : 'errors';
  return `Found ${String(warnings,)} ${warningWord} and ${String(errors,)} ${errorWord}.\n`;
}

/**
 A stand-in task runner that answers each package folder from a table and records the folders it was asked to lint.

 @param answers - folder to answer; a folder not named fails with no summary

 @returns the runner and the folders in the order they were asked for

 @example
 ```ts
 const { runTask, asked } = recordingTasks({ answers: new Map([[RED_PACKAGE, { status: 1, stdout: 'Found 2 warnings and 1 error.\n' }]]), });
 ```
 */
function recordingTasks({ answers, }: {
  readonly answers: ReadonlyMap<string, OxlintProgramAnswer>;
},): {
  readonly runTask: OxlintTaskRunner;
  readonly asked: string[]
} {
  /**
   The folders asked for, in order.
   */
  const asked: string[] = [];
  return {
    asked,
    runTask: async function answer(request,) {
      asked.push(request.folder,);
      return answers.get(request.folder,)
        ?? {
          status: FAILED_STATUS,
          stdout: '',
        };
    },
  };
}

//endregion Fixtures: commits, paths, and stand-ins

await describe({
  name: '',
  children: [
    //region What selects the check
    describe({
      name: 'the Oxlint package check',
      children: [
        it({
          name: 'reads a changed path under a package and leaves every path outside packages alone',
          fn: async () => {
            expect(selectsPath('package/logger/core/src/wait.ts',),).toBe(true,);
            expect(selectsPath('package/logger/core/src/view.tsx',),).toBe(true,);
            expect(selectsPath('package/logger/core/src/load.mts',),).toBe(true,);
            expect(selectsPath('package/logger/core/src/load.cts',),).toBe(true,);
            expect(selectsPath('package/logger/core/README.md',),).toBe(true,);
            expect(selectsPath('package/logger/core/package.json',),).toBe(true,);
            expect(selectsPath('doc/plan/one.md',),).toBe(false,);
            expect(TYPESCRIPT_PATHSPECS,).toContain('*.ts',);
          },
        },),
        it({
          name: 'is not run on a push whose range changes no package path and whose shared inputs stay alone',
          fn: async () => {
            expect(coverageOf({
              check: oxlintCheck(),
              changed: {
                start: SINCE_COMMIT,
                paths: new Set(['doc/plan/one.md',],),
              },
              graph: NO_DECLARATIONS,
            },).changeCount,).toBe(0,);
          },
        },),
      ],
    },),
    //endregion What selects the check
    //region Reading the paths
    describe({
      name: pathsOfListing.name,
      children: [
        it({
          name: 'keeps each non-empty path once in the order Git listed it',
          fn: async () => {
            expect(pathsOfListing({ text: '', },),).toStrictEqual([],);
            expect(pathsOfListing({ text: 'a.ts\0b.ts\0a.ts\0', },),).toStrictEqual(['a.ts', 'b.ts',],);
          },
        },),
      ],
    },),
    describe({
      name: changedTypeScriptFiles.name,
      children: [
        it({
          name: 'diffs a commit range over the TypeScript pathspecs',
          fn: async () => {
            const { run, requests } = recordingGit({ listing: 'package/a/b/src/x.ts\0', },);
            expect(await changedTypeScriptFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              run,
            },),).toStrictEqual(['package/a/b/src/x.ts',],);
            expect(requests[0]?.file,).toBe('git',);
            expect(requests[0]?.args,).toStrictEqual([
              'diff',
              '--name-only',
              '--no-renames',
              '--diff-filter=ACMRT',
              '-z',
              SINCE_COMMIT,
              'HEAD',
              '--',
              ...TYPESCRIPT_PATHSPECS,
            ],);
          },
        },),
        it({
          name: 'lists every tracked TypeScript file for the whole-tree range',
          fn: async () => {
            const { run, requests } = recordingGit({ listing: 'package/a/b/src/x.ts\0', },);
            expect(await changedTypeScriptFiles({
              since: 'whole-tree',
              cwd: '/checkout',
              run,
            },),).toStrictEqual(['package/a/b/src/x.ts',],);
            expect(requests[0]?.args,).toStrictEqual([
              'ls-files',
              '-z',
              '--',
              ...TYPESCRIPT_PATHSPECS,
            ],);
          },
        },),
        it({
          name: 'refuses a Git listing that failed rather than reporting no package to lint',
          fn: async () => {
            let caught: unknown;
            try {
              await changedTypeScriptFiles({
                since: SINCE_COMMIT,
                cwd: '/checkout',
                run: recordingGit({
                  listing: '',
                  status: GIT_FAILURE_STATUS,
                },).run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(OxlintSelectionError,);
            expect((caught as Error).message,).toContain(String(GIT_FAILURE_STATUS,),);
          },
        },),
      ],
    },),
    describe({
      name: packagesOfTypeScriptFiles.name,
      children: [
        it({
          name: 'maps each changed file to its package folder and root files to the root mark, each once and ordered, leaving doc alone',
          fn: async () => {
            expect(packagesOfTypeScriptFiles({ files: [
              'package/b/core/src/one.ts',
              'package/a/core/src/two.ts',
              'package/b/core/src/three.ts',
              'doc/a.ts',
              'oxlint.config.ts',
            ], },),).toStrictEqual(['.', 'package/a/core', 'package/b/core',],);
            expect(packagesOfTypeScriptFiles({ files: ['.changeset/changelog.ts', '.pnpmfile.mjs',], },),)
              .toStrictEqual(['.',],);
            expect(packagesOfTypeScriptFiles({ files: [], },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion Reading the paths
    //region Reading one package's answer
    describe({
      name: parseOxlintFindings.name,
      children: [
        it({
          name: 'reads the last summary line with either plural or singular nouns',
          fn: async () => {
            expect(parseOxlintFindings({
              output: oxlintOutput({ warnings: 2, errors: 1, },),
            },),).toStrictEqual({
              present: true,
              value: { warnings: 2, errors: 1, },
            },);
            expect(parseOxlintFindings({
              output: 'Found 1 warning and 6 errors.\nFound 0 warnings and 1 error.\n',
            },),).toStrictEqual({
              present: true,
              value: { warnings: 0, errors: 1, },
            },);
            expect(parseOxlintFindings({ output: 'no summary here\n', },),).toStrictEqual({ present: false, },);
            expect(parseOxlintFindings({ output: 'Found x warnings and 1 errors.\n', },),).toStrictEqual({ present: false, },);
          },
        },),
      ],
    },),
    describe({
      name: isCleanOxlintRun.name,
      children: [
        it({
          name: 'counts a run clean only when it exited zero and its summary reported no warning and no error',
          fn: async () => {
            expect(isCleanOxlintRun({ answer: {
              status: OK_STATUS,
              stdout: oxlintOutput({ warnings: 0, errors: 0, },),
            }, },),).toBe(true,);
            expect(isCleanOxlintRun({ answer: {
              status: FAILED_STATUS,
              stdout: oxlintOutput({ warnings: 0, errors: 0, },),
            }, },),).toBe(false,);
            expect(isCleanOxlintRun({ answer: {
              status: OK_STATUS,
              stdout: 'Found 0 warnings and 0 errors.\n',
            }, },),).toBe(true,);
            expect(isCleanOxlintRun({ answer: {
              status: OK_STATUS,
              stdout: 'no summary\n',
            }, },),).toBe(false,);
            expect(isCleanOxlintRun({ answer: {
              status: OK_STATUS,
              stdout: oxlintOutput({ warnings: 1, errors: 0, },),
            }, },),).toBe(false,);
          },
        },),
      ],
    },),
    //endregion Reading one package's answer
    //region The step's verdict
    describe({
      name: oxlintChangedPackages.name,
      children: [
        it({
          name: 'runs each changed package once in order, says it passed, and succeeds when every run is clean',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0package/b/core/src/y.ts\0',
            },);
            const { runTask, asked } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            /**
             The lines the check printed.
             */
            const printed: string[] = [];
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              hasTask: async function everyTask() {
                return true;
              },
              print: function keep(line,) {
                printed.push(line,);
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
            },),).toBe(0,);
            expect(asked,).toStrictEqual(['package/a/core', 'package/b/core',],);
            expect(errors,).toStrictEqual([],);
            expect(printed.join('\n',),).toContain('Linting 2 changed package(s)',);
            expect(printed.join('\n',),).toContain('Passed package/a/core: 0 warnings and 0 errors',);
          },
        },),
        it({
          name: 'fails on a red package and prints its full output',
          fn: async () => {
            /**
             The full output of a package with two warnings and one error.
             */
            const failedOutput = `  ! typescript(no-unsafe-assignment)\n${oxlintOutput({ warnings: 2, errors: 1, },)}`;
            const { run: runGit } = recordingGit({ listing: 'package/a/core/src/x.ts\0', },);
            const { runTask } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: FAILED_STATUS, stdout: failedOutput, },],
              ],),
            },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            /**
             What the check printed.
             */
            const printed: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              hasTask: async function everyTask() {
                return true;
              },
              print: function keep(line,) {
                printed.push(line,);
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain('::error::package/a/core failed Oxlint with 2 warnings and 1 errors (exit status 1)',);
            expect(printed.join('\n',),).toContain('typescript(no-unsafe-assignment)',);
          },
        },),
        it({
          name: 'fails when a package exits zero without an Oxlint summary, so a lost answer cannot look clean',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: 'package/a/core/src/x.ts\0', },);
            const { runTask } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: 'nothing from the linter\n', },],
              ],),
            },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The line is not asserted in this case.
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain('exit status 0 with no Oxlint summary',);
          },
        },),
        it({
          name: 'names every red package and records it, even when another selected package passed',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: 'package/a/core/src/x.ts\0package/b/core/src/y.ts\0', },);
            const { runTask } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: FAILED_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 2, },), },],
              ],),
            },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            /**
             The red packages the check reported for its record.
             */
            const red: string[][] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The error line is the assertion.
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
              onRecord: async function keepRed({ redPackages, },) {
                red.push([...redPackages,],);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain('::error::package/b/core failed Oxlint with 0 warnings and 2 errors (exit status 1)',);
            expect(red,).toStrictEqual([['package/b/core',],],);
          },
        },),
        it({
          name: 'lints the root\'s own files with their paths when the root mark is selected, and prints each file as passed',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: '.changeset/changelog.ts\0.pnpmfile.mjs\0oxlint.config.ts\0',
            },);
            /**
             What each lint run was asked.
             */
            const asked: { readonly folder: string; readonly paths?: readonly string[]; }[] = [];
            /**
             The lines the check printed.
             */
            const printed: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask: async function record(request,) {
                asked.push({ folder: request.folder, ...(request.paths === undefined ? {} : { paths: request.paths, }), },);
                return { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), };
              },
              packages: '.',
              hasTask: async function everyTask() {
                return true;
              },
              print: function keep(line,) {
                printed.push(line,);
              },
              printError: function ignoreError() {
                // No error is expected.
              },
            },),).toBe(0,);
            expect(asked,).toStrictEqual([{
              folder: '.',
              paths: ['.changeset/changelog.ts', '.pnpmfile.mjs', 'oxlint.config.ts',],
            },],);
            expect(printed,).toContain('Passed .changeset/changelog.ts: 0 warnings and 0 errors',);
            expect(printed,).toContain('Passed .pnpmfile.mjs: 0 warnings and 0 errors',);
            expect(printed,).toContain('Passed oxlint.config.ts: 0 warnings and 0 errors',);
          },
        },),
        it({
          name: 'names the root\'s own files when their lint fails and records the root mark red',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: 'oxlint.config.ts\0', },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            /**
             The red folders the check reported for its record.
             */
            const red: string[][] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask: async function failing() {
                return { status: FAILED_STATUS, stdout: `  ! typescript(no-explicit-any)\n${oxlintOutput({ warnings: 0, errors: 1, },)}`, };
              },
              packages: '.',
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The error line is the assertion.
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
              onRecord: async function keepRed({ redPackages, },) {
                red.push([...redPackages,],);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain("::error::the root's own files failed Oxlint with 0 warnings and 1 errors (exit status 1)",);
            expect(red,).toStrictEqual([['.',],],);
          },
        },),
        it({
          name: 'fails the root mark red without running Oxlint when it finds no root file to lint',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: '', },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            /**
             The red folders the check reported for its record.
             */
            const red: string[][] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask: async function unexpected() {
                throw new Error('lint must not run without a root file',);
              },
              packages: '.',
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The error line is the assertion.
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
              onRecord: async function keepRed({ redPackages, },) {
                red.push([...redPackages,],);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain("::error::the root's own files found no source file to lint");
            expect(red,).toStrictEqual([['.',],],);
          },
        },),
        it({
          name: 'lints the packages the check chooser selected, in order, and records an empty red list when all pass',
          fn: async () => {
            const { run: runGit, requests } = recordingGit({ listing: '', },);
            const { runTask, asked } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            /**
             The red packages the check reported for its record.
             */
            const red: string[][] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              packages: 'package/b/core package/a/core package/b/core',
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The lines are not asserted in this case.
              },
              printError: function ignoreError() {
                // No error is expected.
              },
              onRecord: async function keepRed({ redPackages, },) {
                red.push([...redPackages,],);
              },
            },),).toBe(0,);
            expect(asked,).toStrictEqual(['package/a/core', 'package/b/core',],);
            expect(requests,).toStrictEqual([],);
            expect(red,).toStrictEqual([[],],);
          },
        },),
        it({
          name: 'lints only the packages this matrix shard takes from the sorted selection',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: '', },);
            const { runTask, asked } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/c/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/d/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              packages: 'package/d/core package/a/core package/c/core package/b/core',
              shard: { index: 2, total: 2, },
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The lines are not asserted in this case.
              },
              printError: function ignoreError() {
                // No error is expected.
              },
            },),).toBe(0,);
            expect(asked,).toStrictEqual(['package/b/core', 'package/d/core',],);
          },
        },),
        it({
          name: 'skips a changed package whose task listing has no Oxlint task, and prepares once before linting',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0package/b/core/src/y.ts\0',
            },);
            const { runTask, asked } = recordingTasks({
              answers: new Map([
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            /**
             How many times the checkout was prepared.
             */
            let prepared = 0;
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              hasTask: async function onlyB(request,) {
                return request.folder === 'package/b/core';
              },
              print: function ignore() {
                // The run's lines are not asserted in this case.
              },
              printError: function ignoreError() {
                // No error is expected.
              },
              prepare: async function prepare() {
                prepared += 1;
              },
            },),).toBe(0,);
            expect(asked,).toStrictEqual(['package/b/core',],);
            expect(prepared,).toBe(1,);
          },
        },),
        it({
          name: 'builds a changed package that declares a build task before linting it, and leaves the lint out when its build fails',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0package/b/core/src/y.ts\0',
            },);
            /**
             The events in the order the check made them.
             */
            const events: string[] = [];
            const { runTask } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask: async function recordLint(request,) {
                events.push(`lint ${request.folder}`,);
                return await runTask(request,);
              },
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function onlyA(request,) {
                return request.folder === 'package/a/core';
              },
              runBuild: async function buildA(request,) {
                events.push(`build ${request.folder}`,);
                if (request.folder === 'package/a/core') {
                  return { status: OK_STATUS, stdout: '', };
                }
                throw new Error('the package without a build task was built',);
              },
              prepare: async function prepare() {
                events.push('prepare',);
              },
              print: function ignore() {
                // The lines are not asserted in this case.
              },
              printError: function ignoreError() {
                // No error is expected.
              },
            },),).toBe(0,);
            expect(events,).toStrictEqual([
              'prepare',
              'build package/a/core',
              'lint package/a/core',
              'lint package/b/core',
            ],);
            const { run: failedGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0',
            },);
            const failedErrors: string[] = [];
            const failedPrinted: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: failedGit,
              runTask: async function unexpected() {
                throw new Error('lint must not run after its build failed',);
              },
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function everyBuild() {
                return true;
              },
              runBuild: async function failingBuild() {
                return { status: FAILED_STATUS, stdout: 'build broke\n', };
              },
              print: function keep(line,) {
                failedPrinted.push(line,);
              },
              printError: function keepError(line,) {
                failedErrors.push(line,);
              },
            },),).toBe(1,);
            expect(failedErrors.join('\n',),).toContain('::error::package/a/core failed its build before Oxlint with exit status 1',);
            expect(failedPrinted.join('\n',),).toContain('build broke',);
          },
        },),
        it({
          name: 'fails and records a package whose build fails before its lint',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0',
            },);
            const errors: string[] = [];
            const red: string[][] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask: async function unexpected() {
                throw new Error('lint must not run after its build failed',);
              },
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function everyBuild() {
                return true;
              },
              runBuild: async function failingBuild() {
                return { status: FAILED_STATUS, stdout: '', };
              },
              print: function ignore() {
                // The error line is the assertion.
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
              onRecord: async function keepRed({ redPackages, },) {
                red.push([...redPackages,],);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain('::error::package/a/core failed its build before Oxlint with exit status 1',);
            expect(red,).toStrictEqual([['package/a/core',],],);
          },
        },),
        it({
          name: 'builds an imported workspace dependency before the package whose source reads its output, and leaves a package with no imported build alone',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0package/b/core/src/y.ts\0',
            },);
            /**
             The events in the order the check made them.
             */
            const events: string[] = [];
            const { runTask } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function noOwnBuild() {
                return false;
              },
              dependencyFoldersOf: async function dependencyOfA(request,) {
                return request.folder === 'package/a/core' ? ['package/dep/core',] : [];
              },
              runBuild: async function recordBuild(request,) {
                events.push(`build ${request.folder}`,);
                return { status: OK_STATUS, stdout: '', };
              },
              runTask: async function recordLint(request,) {
                events.push(`lint ${request.folder}`,);
                return await runTask(request,);
              },
              print: function ignore() {
                // The lines are not asserted in this case.
              },
              printError: function ignoreError() {
                // No error is expected.
              },
            },),).toBe(0,);
            expect(events,).toStrictEqual([
              'build package/dep/core',
              'lint package/a/core',
              'lint package/b/core',
            ],);
          },
        },),
        it({
          name: 'builds a shared imported dependency once across the changed packages',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0package/b/core/src/y.ts\0',
            },);
            /**
             The folders the check built.
             */
            const built: string[] = [];
            const { runTask } = recordingTasks({
              answers: new Map([
                ['package/a/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
                ['package/b/core', { status: OK_STATUS, stdout: oxlintOutput({ warnings: 0, errors: 0, },), },],
              ],),
            },);
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask,
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function noOwnBuild() {
                return false;
              },
              dependencyFoldersOf: async function sharedDependency() {
                return ['package/dep/core',];
              },
              runBuild: async function recordBuild(request,) {
                built.push(request.folder,);
                return { status: OK_STATUS, stdout: '', };
              },
              print: function ignore() {
                // The lines are not asserted in this case.
              },
              printError: function ignoreError() {
                // No error is expected.
              },
            },),).toBe(0,);
            expect(built,).toStrictEqual(['package/dep/core',],);
          },
        },),
        it({
          name: 'stops linting a package when its imported dependency build fails and names the dependency',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0',
            },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function noOwnBuild() {
                return false;
              },
              dependencyFoldersOf: async function oneDependency() {
                return ['package/dep/core',];
              },
              runBuild: async function failedDependency() {
                return { status: FAILED_STATUS, stdout: 'dependency broke\n', };
              },
              runTask: async function unexpected() {
                throw new Error('lint must not run after its dependency build failed',);
              },
              print: function ignore() {
                // The build output is asserted on errors only.
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain('::error::package/a/core failed before Oxlint: its imported dependency package/dep/core failed its build with exit status 1',);
          },
        },),
        it({
          name: 'names a package whose needed build cannot run on a CI runner as not looked at, with no lint finding, and fails the check',
          fn: async () => {
            const { run: runGit } = recordingGit({
              listing: 'package/a/core/src/x.ts\0',
            },);
            /**
             The error lines the check printed.
             */
            const errors: string[] = [];
            /**
             The lines the check printed.
             */
            const printed: string[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              hasTask: async function everyTask() {
                return true;
              },
              hasBuild: async function needsBuild() {
                return true;
              },
              runBuild: async function unavailableBuild() {
                return {
                  status: FAILED_STATUS,
                  stdout: '',
                  unavailable: 'it needs a build and declares no build or build:js task to run on this machine',
                };
              },
              runTask: async function unexpected() {
                throw new Error('lint must not run when its build cannot run',);
              },
              print: function keep(line,) {
                printed.push(line,);
              },
              printError: function keepError(line,) {
                errors.push(line,);
              },
            },),).toBe(1,);
            expect(errors.join('\n',),).toContain('package/a/core was not looked at');
            expect(errors.join('\n',),).toContain('neither a pass nor a finding of the package');
            expect(errors.join('\n',),).not.toContain('failed Oxlint');
            expect(printed.join('\n',),).not.toContain('Passed package/a/core');
          },
        },),
        it({
          name: 'ends red and records nothing when the plan\'s list names no package, so a lost list cannot clear the red packages',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: '', },);
            /**
             The packages that ended red, as the record step receives them.
             */
            const recorded: (readonly string[])[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              packages: '',
              runTask: async function unexpected() {
                throw new Error('no task should run for an empty list',);
              },
              hasTask: async function everyTask() {
                return true;
              },
              print: function ignore() {
                // The lines go to the step's log in the job.
              },
              printError: function ignoreError() {
                // The lines go to the step's log in the job.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },),).toBe(1,);
            expect(recorded,).toStrictEqual([],);
          },
        },),
        it({
          name: 'keeps a listed package that declares no Oxlint task red',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: '', },);
            /**
             The packages that ended red, as the record step receives them.
             */
            const recorded: (readonly string[])[] = [];
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              packages: 'package/a/core',
              runTask: async function unexpected() {
                throw new Error('a package without the task runs none',);
              },
              hasTask: async function noTask() {
                return false;
              },
              print: function ignore() {
                // The lines go to the step's log in the job.
              },
              printError: function ignoreError() {
                // The lines go to the step's log in the job.
              },
              onRecord: async function record({ redPackages, },) {
                recorded.push(redPackages,);
              },
            },),).toBe(1,);
            expect(recorded,).toStrictEqual([['package/a/core',],],);
          },
        },),
        it({
          name: 'says no changed package has the task and prepares nothing when the range changes no TypeScript package',
          fn: async () => {
            const { run: runGit } = recordingGit({ listing: '', },);
            /**
             The lines the check printed.
             */
            const printed: string[] = [];
            /**
             How many times the checkout was prepared.
             */
            let prepared = 0;
            expect(await oxlintChangedPackages({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit,
              runTask: async function unexpected() {
                throw new Error('no task should run when no package changed',);
              },
              hasTask: async function everyTask() {
                return true;
              },
              print: function keep(line,) {
                printed.push(line,);
              },
              printError: function ignoreError() {
                // No error is expected.
              },
              prepare: async function prepare() {
                prepared += 1;
              },
            },),).toBe(0,);
            expect(printed.join('\n',),).toContain('No changed TypeScript package has an Oxlint task',);
            expect(prepared,).toBe(0,);
          },
        },),
      ],
    },),
    //endregion The known-red list and the step's verdict
  ],
},);
