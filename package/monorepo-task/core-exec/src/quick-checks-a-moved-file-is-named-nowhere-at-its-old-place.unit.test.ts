/**
 The quick check that names every line still naming a moved or deleted file at its old place, run over small made-up
 repositories that hold each way a line names an old place: a folder searched, a table carrying the path below the old
 package, and a file joined to a bare quoted name.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  checkNothingNamesAMovedFileAtItsOldPlace,
  type QuickCheckProgramResult,
  type RunProgramRequest,
} from '../dist/final/node/quick-checks-testing.mjs';

//region The made-up repositories

/**
 The marker a line that means to name an old place carries, with its reason after it.
 */
const THE_OLD_PLACE_MARKER = 'names-the-old-place-on-purpose:';

/**
 How many moved files the cost test moves, the count the landing named for one search rather than one per file.
 */
const MANY_MOVED_FILES = 200;

/**
 The exit status a program that could not start is reported with by a stand-in runner.
 */
const NOT_STARTED_STATUS = 1;

/**
 One made-up repository of two commits, the base and the head.

 @param folder - the scratch folder the repository is made in

 @param atBase - each repository-relative path at the base commit and its text

 @param atHead - each path the head commit writes and its text

 @param deleted - each path the head commit deletes

 @returns the repository folder, its two commits and the environment its Git commands get

 @throws Error when a Git command of the fixture failed
 */
async function repositoryOf({
  folder,
  atBase,
  atHead,
  deleted = [],
}: {
  readonly folder: string;
  readonly atBase: Readonly<Record<string, string>>;
  readonly atHead: Readonly<Record<string, string>>;
  readonly deleted?: readonly string[];
},): Promise<{
  readonly repo: string;
  readonly base: string;
  readonly head: string;
  readonly environment: NodeJS.ProcessEnv;
}> {
  /**
   The folders of the fixture, each written to only by this fixture.
   */
  const home = join(folder, 'home',);
  const runtime = join(folder, 'runtime',);
  const temporary = join(folder, 'tmp',);
  const repo = join(folder, 'repo',);
  await Promise.all([
    mkdir(home, { recursive: true, },),
    mkdir(runtime, { recursive: true, },),
    mkdir(temporary, { recursive: true, },),
    mkdir(repo, { recursive: true, },),
  ],);
  /**
   The environment each Git command of the fixture gets.
   */
  const environment: NodeJS.ProcessEnv = {
    ...environmentACheckChildIsGiven({
      folder,
      home,
      runtime,
      temporary,
    },),
    ...fixtureGitEnvironment({ runtimeDirectory: runtime, },),
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
  };
  /**
   Runs one Git command of the fixture and answers what it wrote, trimmed.

   @param args - the arguments after `git`

   @returns standard output, trimmed

   @throws Error when Git failed
   */
  function fixtureGit(args: readonly string[],): string {
    /**
     What Git answered.
     */
    const result = spawnSync(standingGitProgram, args, {
      cwd: repo,
      env: environment,
      encoding: 'utf8',
    },);
    if (result.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
    return result.stdout.trim();
  }
  fixtureGit(['init', '--quiet', '--initial-branch=main', '.',],);
  await Promise.all(Object.entries(atBase,)
    .map(async function writeBase([path, text,],) {
      await mkdir(
        dirname(join(repo, path,),),
        { recursive: true, },
      );
      await writeFile(
        join(repo, path,),
        text,
      );
    },),);
  fixtureGit(['add', '--all',],);
  fixtureGit(['commit', '--quiet', '--message', 'base',],);
  /**
   The base commit.
   */
  const base = fixtureGit(['rev-parse', 'HEAD',],);
  await Promise.all(Object.entries(atHead,)
    .map(async function writeHead([path, text,],) {
      await mkdir(
        dirname(join(repo, path,),),
        { recursive: true, },
      );
      await writeFile(
        join(repo, path,),
        text,
      );
    },),);
  await Promise.all(deleted.map(async function remove(path: string,) {
    await unlink(join(repo, path,),);
  },),);
  fixtureGit(['add', '--all',],);
  fixtureGit(['commit', '--quiet', '--message', 'head',],);
  return {
    repo,
    base,
    head: fixtureGit(['rev-parse', 'HEAD',],),
    environment,
  };
}

/**
 A runner of the standing Git, which records the first word of each command it starts, so a test counts the Git
 programs the check starts.

 @param options - the environment Git commands get and the list to record each first word in

 @returns the runner the check reads Git through

 @example
 ```ts
 const run = standingGitRunnerOf({ environment, calls: [] });
 ```
 */
function standingGitRunnerOf({
  environment,
  calls,
}: {
  readonly environment: NodeJS.ProcessEnv;
  readonly calls: string[];
},): (request: RunProgramRequest,) => Promise<QuickCheckProgramResult> {
  return async function run(request: RunProgramRequest,): Promise<QuickCheckProgramResult> {
    calls.push(request.args[0] ?? '',);
    /**
     What the standing Git answered.
     */
    const result = spawnSync(standingGitProgram, request.args, {
      cwd: request.cwd,
      env: environment,
      encoding: 'utf8',
      ...(request.input === undefined ? {} : { input: request.input, }),
    },);
    if (result.status === null) {
      return {
        status: NOT_STARTED_STATUS,
        stdout: '',
        stderr: result.stderr,
      };
    }
    return {
      status: result.status,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  };
}

//endregion The made-up repositories

await describe({
  name: '',
  children: [
    describe({
      name: checkNothingNamesAMovedFileAtItsOldPlace.name,
      children: [
        it({
          name: 'names a line that searches the folder a moved file left, with the new place beside it',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-folder-',),);
            /**
             The moved file's text, which Git finds again under the new package.
             */
            const text = 'pub fn quiet_window() {}\n';
            /**
             The made-up repository.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: {
                'package/alpha/old/src/deep/quiet_window.rs': text,
                'package/alpha/searcher/src/finder.ts': 'const FOLDER = join(ROOT, \'package/alpha/old/src/deep\');\n',
              },
              atHead: {
                'package/beta/moved/src/deep/quiet_window.rs': text,
              },
              deleted: ['package/alpha/old/src/deep/quiet_window.rs',],
            },);
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls: [],
              },),
            },);
            expect(found.failed,).toBe(true,);
            expect(found.reasons,).toEqual([
              'package/alpha/searcher/src/finder.ts:1: names package/alpha/old/src/deep/quiet_window.rs,'
                + ' which is now package/beta/moved/src/deep/quiet_window.rs',
            ],);
          },
        },),
        it({
          name: 'names a table carrying the path of a moved file below its old package',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-table-',),);
            /**
             The moved file's text, which Git finds again under the new package.
             */
            const text = 'pub fn hooks_off() {}\n';
            /**
             The made-up repository.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: {
                'package/alpha/old/src/keys/hooks_off.rs': text,
                'package/gamma/table/src/table.rs': 'const ROW: &str = r#"src/keys/hooks_off.rs";\n',
              },
              atHead: {
                'package/beta/moved/src/hooks_off.rs': text,
              },
              deleted: ['package/alpha/old/src/keys/hooks_off.rs',],
            },);
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls: [],
              },),
            },);
            expect(found.failed,).toBe(true,);
            expect(found.reasons,).toEqual([
              'package/gamma/table/src/table.rs:1: names package/alpha/old/src/keys/hooks_off.rs,'
                + ' which is now package/beta/moved/src/hooks_off.rs',
            ],);
          },
        },),
        it({
          name: 'names a line joining a folder with the bare quoted name of a moved file',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-bare-name-',),);
            /**
             The moved file's text, which Git finds again under the new package.
             */
            const text = 'pub const LIMIT: u8 = 1;\n';
            /**
             The made-up repository, whose old package still holds another file so its `src` folder stays.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: {
                'package/alpha/old/src/constants.rs': text,
                'package/alpha/old/src/kept.rs': 'pub fn kept() {}\n',
                'package/other/tool/src/pins.ts': 'const limit = join(OLD_SRC, \'constants.rs\');\n',
              },
              atHead: {
                'package/beta/moved/src/constants.rs': text,
              },
              deleted: ['package/alpha/old/src/constants.rs',],
            },);
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls: [],
              },),
            },);
            expect(found.failed,).toBe(true,);
            expect(found.reasons,).toEqual([
              'package/other/tool/src/pins.ts:1: names package/alpha/old/src/constants.rs,'
                + ' which is now package/beta/moved/src/constants.rs',
            ],);
          },
        },),
        it({
          name: 'names the old path of a deleted file and says it was deleted',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-deleted-',),);
            /**
             The made-up repository, whose head commit deletes the file.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: {
                'package/alpha/old/src/gone.ts': 'export const gone = 1;\n',
                'package/beta/user/src/reader.ts': 'const gone = \'package/alpha/old/src/gone.ts\';\n',
              },
              atHead: {},
              deleted: ['package/alpha/old/src/gone.ts',],
            },);
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls: [],
              },),
            },);
            expect(found.failed,).toBe(true,);
            expect(found.reasons,).toEqual([
              'package/beta/user/src/reader.ts:1: names package/alpha/old/src/gone.ts, which was deleted',
            ],);
          },
        },),
        it({
          name: 'names a bare name like mod.rs only with its folder',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-mod-rs-',),);
            /**
             The moved file's text, which Git finds again under the new package.
             */
            const text = 'pub mod deep;\n';
            /**
             The made-up repository, whose user names `mod.rs` both alone and with its folder.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: {
                'package/alpha/old/src/deep/mod.rs': text,
                'package/beta/user/src/lister.ts': 'const alone = "mod.rs";\nconst withFolder = "deep/mod.rs";\n',
              },
              atHead: {
                'package/gamma/moved/src/deep/mod.rs': text,
              },
              deleted: ['package/alpha/old/src/deep/mod.rs',],
            },);
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls: [],
              },),
            },);
            expect(found.failed,).toBe(true,);
            expect(found.reasons,).toEqual([
              'package/beta/user/src/lister.ts:2: names package/alpha/old/src/deep/mod.rs,'
                + ' which is now package/gamma/moved/src/deep/mod.rs',
            ],);
          },
        },),
        it({
          name: 'names a page that still names an old place without making the check red',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-page-',),);
            /**
             The moved file's text, which Git finds again under the new package.
             */
            const text = 'pub fn moved() {}\n';
            /**
             The made-up repository.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: {
                'package/alpha/old/src/moved.rs': text,
                'doc/troubleshooting/a-page.md': 'The rule lives in `package/alpha/old/src/moved.rs`.\n',
              },
              atHead: {
                'package/beta/moved/src/moved.rs': text,
              },
              deleted: ['package/alpha/old/src/moved.rs',],
            },);
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls: [],
              },),
            },);
            expect(found.failed,).toBe(false,);
            expect(found.reasons,).toEqual([
              'page doc/troubleshooting/a-page.md:1: names package/alpha/old/src/moved.rs,'
                + ' which is now package/beta/moved/src/moved.rs',
            ],);
          },
        },),
        it({
          name: 'leaves out a line marked as naming the old place on purpose, and reports a marker with no reason',
          fn: async () => {
            await using marked = await mkdtempDisposable(join(scratchRoot(), 'old-place-marked-',),);
            /**
             The moved file's text, which Git finds again under the new package.
             */
            const text = 'pub fn moved() {}\n';
            /**
             The made-up repository whose line carries the marker and its reason.
             */
            const markedRepository = await repositoryOf({
              folder: marked.path,
              atBase: {
                'package/alpha/old/src/moved.rs': text,
                'package/beta/user/src/record.ts': `// package/alpha/old/src/moved.rs ${THE_OLD_PLACE_MARKER} the record names it as it stood\n`,
              },
              atHead: {
                'package/beta/moved/src/moved.rs': text,
              },
              deleted: ['package/alpha/old/src/moved.rs',],
            },);
            /**
             What the check found over the marked line.
             */
            const markedFound = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: markedRepository.repo,
              base: markedRepository.base,
              head: markedRepository.head,
              runProgram: standingGitRunnerOf({
                environment: markedRepository.environment,
                calls: [],
              },),
            },);
            expect(markedFound.failed,).toBe(false,);
            expect(markedFound.reasons,).toEqual([],);
            expect(markedFound.notWorthNaming,).toBe(1,);
            await using unmarked = await mkdtempDisposable(join(scratchRoot(), 'old-place-no-reason-',),);
            /**
             The made-up repository whose marker carries no reason.
             */
            const unmarkedRepository = await repositoryOf({
              folder: unmarked.path,
              atBase: {
                'package/alpha/old/src/moved.rs': text,
                'package/beta/user/src/record.ts': `// package/alpha/old/src/moved.rs ${THE_OLD_PLACE_MARKER}\n`,
              },
              atHead: {
                'package/beta/moved/src/moved.rs': text,
              },
              deleted: ['package/alpha/old/src/moved.rs',],
            },);
            /**
             What the check found over the marker with no reason.
             */
            const unmarkedFound = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: unmarkedRepository.repo,
              base: unmarkedRepository.base,
              head: unmarkedRepository.head,
              runProgram: standingGitRunnerOf({
                environment: unmarkedRepository.environment,
                calls: [],
              },),
            },);
            expect(unmarkedFound.failed,).toBe(true,);
            expect(unmarkedFound.reasons,).toEqual([
              `package/beta/user/src/record.ts:1: names package/alpha/old/src/moved.rs, which is now`
                + ` package/beta/moved/src/moved.rs; the marker ${THE_OLD_PLACE_MARKER} needs a reason after it`,
            ],);
          },
        },),
        it({
          name: 'names nothing when the range moves or deletes no tracked file',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-edited-',),);
            /**
             The made-up repository whose head commit only edits a file.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase: { 'package/alpha/old/src/kept.ts': 'export const kept = 1;\n', },
              atHead: { 'package/alpha/old/src/kept.ts': 'export const kept = 2;\n', },
            },);
            /**
             The Git commands the check started.
             */
            const calls: string[] = [];
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls,
              },),
            },);
            expect(found,).toEqual({
              failed: false,
              reasons: [],
              notWorthNaming: 0,
            },);
            expect(calls,).toEqual(['diff',],);
          },
        },),
        it({
          name: 'starts one Git search however many files the range moves',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'old-place-many-moves-',),);
            /**
             The files at the base commit and the ones the head commit moves them to.
             */
            const atBase: Record<string, string> = {};
            const atHead: Record<string, string> = {};
            for (let index = 0; index < MANY_MOVED_FILES; index += 1) {
              /**
               The file's text, which Git finds again under the new package.
               */
              const text = `pub fn moved_${String(index,)}() {}\n`;
              atBase[`package/alpha/old/src/deep/file_${String(index,)}.rs`] = text;
              atHead[`package/beta/moved/src/deep/file_${String(index,)}.rs`] = text;
            }
            /**
             A line in another package naming the first old path.
             */
            const user = 'package/beta/user/src/user.ts';
            atBase[user] = 'const first = \'package/alpha/old/src/deep/file_0.rs\';\n';
            /**
             The made-up repository.
             */
            const { repo, base, head, environment, } = await repositoryOf({
              folder: fixture.path,
              atBase,
              atHead,
              deleted: Object.keys(atBase,)
                .filter(function isNotTheUser(file: string,): boolean {
                  return file !== user;
                },),
            },);
            /**
             The Git commands the check started.
             */
            const calls: string[] = [];
            /**
             What the check found.
             */
            const found = await checkNothingNamesAMovedFileAtItsOldPlace({
              root: repo,
              base,
              head,
              runProgram: standingGitRunnerOf({
                environment,
                calls,
              },),
            },);
            expect(found.failed,).toBe(true,);
            expect(found.reasons,).toEqual([
              `${user}:1: names package/alpha/old/src/deep/file_0.rs,`
                + ' which is now package/beta/moved/src/deep/file_0.rs',
            ],);
            expect(calls,).toEqual(['diff', 'ls-tree', 'grep',],);
          },
        },),
      ],
    },),
  ],
},);
