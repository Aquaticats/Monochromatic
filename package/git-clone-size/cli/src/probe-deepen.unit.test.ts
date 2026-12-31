/**
 Tests the deepen probe and its commit-count probe against real throwaway
 repositories: a healthy shallow clone yields a deepen result, while an
 unknown commit count is reported as {@link NO_DEEPEN} and never as zero.
 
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
  countCommits,
  NO_DEEPEN,
  NO_REV_LIST,
  probeDeepen,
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
 Creates a bare repository with an unborn HEAD, so rev-list has no commit to
 count.
 
 @param path - bare repository folder to create
 
 @returns nothing; the bare repository stands at `path`
 */
function makeUnbornBareRepo(path: string): void {
  execFileSync(standingGitProgram, ['init', '-q', '--bare', path,], { env: fixtureGitEnvironment(), },);
}

/**
 Clones a local source into a bare depth-1 shallow clone that keeps its origin,
 so the deepen probe has history to fetch.
 
 @param source - repository the clone reads from
 
 @param clonePath - bare shallow clone folder to create
 
 @returns nothing; the shallow clone stands at `clonePath`
 */
function makeShallowBareClone(source: string, clonePath: string): void {
  execFileSync(standingGitProgram, [
    'clone',
    '--bare',
    '--depth',
    '1',
    `file://${source}`,
    clonePath,
  ], { env: fixtureGitEnvironment(), },);
}

/**
 Commit count of the repository fixtures.
 */
const COMMITS = 3;

/**
 Longer history for the shallow clone the deepen walk fetches from.
 */
const LONG_COMMITS = 40;

await describe({
  name: '',
  children: [
    describe({
      name: countCommits.name,
      children: [
        it({
          name: 'counts commits on a repository with history',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-deepen-',);
            const repo = join(dir.path, 'repo',);
            makeRepo(repo, COMMITS,);
            expect(await countCommits({ clonePath: repo, },),).toBe(COMMITS,);
          },
        }),

        it({
          name: 'reports not known instead of zero when rev-list fails',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-deepen-',);
            const repo = join(dir.path, 'unborn.git',);
            makeUnbornBareRepo(repo,);
            expect(await countCommits({ clonePath: repo, },),).toBe(NO_REV_LIST,);
          },
        }),
      ],
    }),

    describe({
      name: probeDeepen.name,
      children: [
        it({
          name: 'reports the walked commit count on a real shallow clone',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-deepen-',);
            const source = join(dir.path, 'source',);
            const clone = join(dir.path, 'shallow.git',);
            makeRepo(source, LONG_COMMITS,);
            makeShallowBareClone(source, clone,);
            const result = await probeDeepen({
              clonePath: clone,
              signal: AbortSignal.timeout(60_000,),
            },);
            expect(result,).not.toBe(NO_DEEPEN,);
            if (result === NO_DEEPEN)
              throw new Error('deepen probe yielded NO_DEEPEN',);
            expect(result.observedCommits,).toBe(LONG_COMMITS,);
            expect(result.marginalPoint,).toBeGreaterThan(0,);
          },
          timeout: 60_000,
        }),

        it({
          name: 'yields NO_DEEPEN when the clone commit count is not known',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-deepen-',);
            const repo = join(dir.path, 'unborn.git',);
            makeUnbornBareRepo(repo,);
            const result = await probeDeepen({
              clonePath: repo,
              signal: AbortSignal.timeout(60_000,),
            },);
            expect(result,).toBe(NO_DEEPEN,);
          },
          timeout: 60_000,
        }),
      ],
    }),
  ],
},);
