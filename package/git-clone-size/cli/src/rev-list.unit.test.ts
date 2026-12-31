/**
 Tests the shared `git rev-list` probe helper against real throwaway
 repositories: a successful listing returns git's stdout, while a failing git
 or an empty listing reports the count as not known instead of zero.
 
 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { join, } from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  gitRevList,
  NO_REV_LIST,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

/**
 A scratch directory that removes itself at the end of a `using` scope.
 */
type DisposableDir = { readonly path: string; readonly [Symbol.dispose]: () => void; };

/**
 Creates a self-cleaning temp directory.
 
 @param prefix - leading name fragment
 
 @returns disposable directory handle
 */
function disposableDir(prefix: string): DisposableDir {
  const path = mkdtempSync(join(scratchRoot(), prefix));
  return {
    path,
    [Symbol.dispose]() {
      rmSync(path, { force: true, recursive: true, },);
    },
  };
}

/**
 Creates a throwaway git repo with `commits` explicit-pathspec commits, each
 adding one root file.
 
 @param path - repository folder to create
 
 @param commits - number of commits to create
 
 @returns nothing; the repository stands at `path`
 */
function makeRepo(path: string, commits: number): void {
  execFileSync(standingGitProgram, ['init', '-q', path,], { env: fixtureGitEnvironment(), },);
  execFileSync(standingGitProgram, ['-C', path, 'config', 'user.email', 't@t.t',], { env: fixtureGitEnvironment(), },);
  execFileSync(standingGitProgram, ['-C', path, 'config', 'user.name', 't',], { env: fixtureGitEnvironment(), },);
  for (let i = 0; i < commits; i += 1) {
    const file = `file${String(i)}.txt`;
    writeFileSync(join(path, file), `content ${String(i)} with some bytes\n`,);
    execFileSync(standingGitProgram, ['-C', path, 'add', file,], { env: fixtureGitEnvironment(), },);
    execFileSync(standingGitProgram, ['-C', path, 'commit', '-q', '-m', `commit ${String(i)}`, file,], { env: fixtureGitEnvironment(), },);
  }
}

/**
 Creates a throwaway bare repository with an unborn HEAD, so `git rev-list`
 has no commit to walk.
 
 @param path - bare repository folder to create
 
 @returns nothing; the bare repository stands at `path`
 */
function makeEmptyBareRepo(path: string): void {
  execFileSync(standingGitProgram, ['init', '-q', '--bare', path,], { env: fixtureGitEnvironment(), },);
}

/**
 Commit count the fixtures create; expectations derive from it.
 */
const COMMITS = 3;

await describe({
  name: gitRevList.name,
  children: [
    it({
      name: 'returns the trimmed listing when git exits zero with output',
      fn: async ({ expect, }) => {
        using dir = disposableDir('gcs-revlist-',);
        const repo = join(dir.path, 'repo',);
        makeRepo(repo, COMMITS,);
        const stdout = await gitRevList({
          clonePath: repo,
          args: [
            '--count',
            'HEAD',
          ],
        },);
        expect(stdout,).toBe(String(COMMITS,),);
      },
    }),

    it({
      name: 'reports not known when git exits non-zero',
      fn: async ({ expect, }) => {
        using dir = disposableDir('gcs-revlist-',);
        const repo = join(dir.path, 'empty.git',);
        makeEmptyBareRepo(repo,);
        const stdout = await gitRevList({
          clonePath: repo,
          args: [
            '--count',
            'HEAD',
          ],
        },);
        expect(stdout,).toBe(NO_REV_LIST,);
      },
    }),

    it({
      name: 'reports not known when git prints nothing on a zero exit',
      fn: async ({ expect, }) => {
        using dir = disposableDir('gcs-revlist-',);
        const repo = join(dir.path, 'empty.git',);
        makeEmptyBareRepo(repo,);
        const stdout = await gitRevList({
          clonePath: repo,
          args: [
            '--objects',
            '--all',
          ],
        },);
        expect(stdout,).toBe(NO_REV_LIST,);
      },
    }),
  ],
},);
