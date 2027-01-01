/**
 Starts the built `repository-move-scan` command as a person does, on a disposable repository with worktrees in the
 states a move would strand, and reads the table it wrote.

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { createHash, } from 'node:crypto';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  readFile,
  realpath,
  rm,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Constants

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/list-uncommitted-work.mjs', import.meta.url,),);

/**
 First line of the table, which the guided runner reads by position.
 */
const TABLE_HEADER = 'path\tstate\tchanged\tuntracked\tunfinished\tindexLock\thead\tindexSha256';

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program and waits for it.
 */
const execFileAsync = promisifyExecFile(execFile,);

//endregion Constants

//region Helpers

/**
 Run Git in the fixture, with no setting and no session place of this account.

 @param folder - folder Git works in

 @param args - Git arguments

 @returns standard output without its closing newline

 @example
 ```ts
 await fixtureGit({ folder: '/a/repository', args: ['init'] });
 ```
 */
async function fixtureGit({
  folder,
  args,
}: {
  readonly folder: string;
  readonly args: readonly string[];
},): Promise<string> {
  return (await execFileAsync(
    standingGitProgram,
    [
      '-C',
      folder,
      '-c',
      'user.name=fixture',
      '-c',
      'user.email=fixture@example.invalid',
      ...args,
    ],
    { env: fixtureGitEnvironment(), },
  )).stdout
    .trimEnd();
}

/**
 Make a repository with one commit of one file.

 @param main - folder that becomes the main checkout

 @example
 ```ts
 await makeRepository('/a/disposable/main');
 ```
 */
async function makeRepository(main: string,): Promise<void> {
  await mkdir(main,);
  await fixtureGit({ folder: main, args: ['init', '--quiet', '--initial-branch=main',], },);
  await writeFile(join(main, 'kept.txt',), 'first\n', 'utf8',);
  await fixtureGit({ folder: main, args: ['add', 'kept.txt',], },);
  await fixtureGit({ folder: main, args: ['commit', '--quiet', '--message=first',], },);
}

/**
 Start the command with no program on its `PATH`; it starts the standing Git by its own path.

 @param folder - disposable folder, the command's home

 @param args - command-line arguments

 @returns exit status and both streams

 @example
 ```ts
 await startCommand({ folder: '/a/disposable/folder', args: [] });
 ```
 */
async function startCommand({
  folder,
  args,
}: {
  readonly folder: string;
  readonly args: readonly string[];
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The started command.
   */
  const child = spawn(process.execPath, [COMMAND_PATH, ...args,], {
    cwd: folder,
    env: {
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      HOME: folder,
      PATH: '',
      TMPDIR: folder,
    },
    stdio: ['ignore', 'pipe', 'pipe',],
    timeout: COMMAND_DEADLINE_MS,
  },);
  /**
   Arguments of the close event, of which the first is the exit status.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   What it printed and how it ended, read together so a full pipe never holds it.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
  };
}

/**
 The row a readable worktree has to get.

 @param path - worktree

 @param counts - columns between the state and the commit

 @returns the row, with the commit and the index digest read from the worktree itself

 @example
 ```ts
 await rowOf({ path: '/a/worktree', counts: '0\t0\t\tfalse' });
 ```
 */
async function rowOf({
  path,
  counts,
}: {
  readonly path: string;
  readonly counts: string;
},): Promise<string> {
  /**
   The worktree's own Git folder.
   */
  const gitFolder = await fixtureGit({ folder: path, args: ['rev-parse', '--absolute-git-dir',], },);
  /**
   Digest of its index file.
   */
  const digest = createHash('sha256',)
    .update(await readFile(join(gitFolder, 'index',),),)
    .digest('hex',);
  return `${path}\tok\t${counts}\t${await fixtureGit({ folder: path, args: ['rev-parse', 'HEAD',], },)}\t${digest}`;
}

//endregion Helpers

await describe({
  name: 'the started repository-move-scan command',
  children: [
    it({
      name: 'tables what a move would strand in every worktree and changes no index',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'repository-move-scan-started-', },);
        /**
         The fixture folder by the spelling Git prints.
         */
        const root = await realpath(folder.path,);
        const main = join(root, 'main-checkout',);
        const changed = join(root, 'changed',);
        const stopped = join(root, 'stopped-merge',);
        const gone = join(root, 'gone',);
        await makeRepository(main,);
        await [changed, stopped, gone,].reduce(
          async function inOrder(before: Promise<unknown>, path,): Promise<unknown> {
            await before;
            return await fixtureGit({ folder: main, args: ['worktree', 'add', '--quiet', '--detach', path,], },);
          },
          Promise.resolve(),
        );
        await writeFile(join(changed, 'kept.txt',), 'second\n', 'utf8',);
        await writeFile(join(changed, 'new.txt',), 'new\n', 'utf8',);
        /**
         Git folder of the worktree whose merge and lock are left standing.
         */
        const stoppedGitFolder = await fixtureGit({ folder: stopped, args: ['rev-parse', '--absolute-git-dir',], },);
        await writeFile(
          join(stoppedGitFolder, 'MERGE_HEAD',),
          `${await fixtureGit({ folder: main, args: ['rev-parse', 'HEAD',], },)}\n`,
          'utf8',
        );
        await writeFile(join(stoppedGitFolder, 'index.lock',), '', 'utf8',);
        await rm(gone, { recursive: true, },);
        // An unchanged file with another time: a `git status` that may write would refresh the index for it.
        await utimes(join(main, 'kept.txt',), new Date(0,), new Date(0,),);
        /**
         Rows read from the fixture before the command looks at it, so a changed index shows as a difference.
         */
        const expectedRows = [
          await rowOf({ path: main, counts: '0\t0\t\tfalse', },),
          await rowOf({ path: changed, counts: '1\t1\t\tfalse', },),
          `${gone}\tmissing\t\t\t\t\t\t`,
          await rowOf({ path: stopped, counts: '0\t0\tMERGE_HEAD\ttrue', },),
        ];
        const table = join(root, 'table.tsv',);
        const { status, stdout, stderr, } = await startCommand({ folder: root, args: [main, table,], },);
        expect(stderr,).toBe('',);
        expect(stdout,).toBe(`4 worktrees listed, 2 with something a move would strand; table in ${table}\n`,);
        expect(status,).toBe(0,);
        expect((await readFile(table, 'utf8',)).split('\n',),).toEqual([TABLE_HEADER, ...expectedRows, '',],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'stops with its usage and writes no table when an argument is missing',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'repository-move-scan-started-', },);
        const main = join(folder.path, 'main-checkout',);
        await makeRepository(main,);
        const { status, stdout, stderr, } = await startCommand({ folder: folder.path, args: [main,], },);
        expect(stderr,).toContain(
          ' STOP: usage: list-uncommitted-work.ts <main worktree> <output file> [timeout seconds]\n',
        );
        expect(stdout,).toBe('',);
        expect(status,).toBe(1,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'stops naming the failed listing and writes no table for a folder that is no repository',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'repository-move-scan-started-', },);
        const table = join(folder.path, 'table.tsv',);
        const { status, stdout, stderr, } = await startCommand({ folder: folder.path, args: [folder.path, table,], },);
        expect(stderr,).toContain(' STOP: cannot list worktrees: ',);
        expect(stderr,).toContain('not a git repository',);
        expect(stdout,).toBe('',);
        expect(status,).toBe(1,);
        await expect(access(table,),).rejects.toThrow('ENOENT',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
