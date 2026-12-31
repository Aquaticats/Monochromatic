/**
 Tests the partial-clone probes and their path-object count against real
 throwaway repositories: healthy clones yield counts, while a failed or empty
 listing leaves the count unknown instead of zero.
 
 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdirSync,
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
  countPathObjects,
  NO_CHURN,
  NO_REV_LIST,
  NO_TREE0,
  partialChurn,
  partialCommitCount,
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
 Creates a throwaway bare repository with an unborn HEAD and no objects.
 
 @param path - bare repository folder to create
 
 @returns nothing; the bare repository stands at `path`
 */
function makeUnbornBareRepo(path: string): void {
  execFileSync(standingGitProgram, ['init', '-q', '--bare', path,], { env: fixtureGitEnvironment(), },);
}

/**
 Commit count of the repository fixtures; each commit adds one root file, so
 the tip holds this many files.
 */
const COMMITS = 3;

/**
 Counts the path-bearing lines of the trimmed `git rev-list --objects --all`
 listing of a fixture, the rule {@link countPathObjects} applies to git's real
 output.
 
 @param repo - repository whose listing is counted
 
 @returns number of listing lines that carry a path
 */
function pathBearingLineCount(repo: string): number {
  const listing = execFileSync(
    standingGitProgram,
    ['-C', repo, 'rev-list', '--objects', '--all',],
    {
      encoding: 'utf8',
      env: fixtureGitEnvironment(),
    },
  )
    .trim();
  return listing
    .split('\n',)
    .filter(function hasPath(line,) {
      return line.includes(' ',);
    },)
    .length;
}

await describe({
  name: '',
  children: [
    describe({
      name: partialCommitCount.name,
      children: [
        it({
          name: 'counts commits across all refs of a real repository',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const source = join(dir.path, 'source',);
            const dest = join(dir.path, 'dest',);
            makeRepo(source, COMMITS,);
            mkdirSync(dest,);
            const result = await partialCommitCount({
              dest,
              signal: AbortSignal.timeout(60_000,),
              url: `file://${source}`,
            },);
            expect(result,).not.toBe(NO_TREE0,);
            if (result === NO_TREE0)
              throw new Error('tree:0 commit count yielded NO_TREE0',);
            expect(result.count,).toBe(COMMITS,);
            expect(result.lowerBound,).toBe(false,);
          },
          timeout: 60_000,
        }),

        it({
          name: 'returns NO_TREE0 when the filtered clone fails',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const dest = join(dir.path, 'dest',);
            mkdirSync(dest,);
            const result = await partialCommitCount({
              dest,
              signal: AbortSignal.timeout(60_000,),
              url: `file://${join(dir.path, 'missing',)}`,
            },);
            expect(result,).toBe(NO_TREE0,);
          },
          timeout: 60_000,
        }),
      ],
    }),

    describe({
      name: countPathObjects.name,
      children: [
        it({
          name: 'counts path-bearing lines of a real repository listing',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const repo = join(dir.path, 'repo',);
            makeRepo(repo, COMMITS,);
            expect(await countPathObjects({ clonePath: repo, },),).toBe(pathBearingLineCount(repo,),);
          },
        }),

        it({
          name: 'reports not known when the listing is empty on a zero exit',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const repo = join(dir.path, 'unborn.git',);
            makeUnbornBareRepo(repo,);
            expect(await countPathObjects({ clonePath: repo, },),).toBe(NO_REV_LIST,);
          },
        }),

        it({
          name: 'reports not known when git fails to list objects',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const notARepo = join(dir.path, 'plain',);
            mkdirSync(notARepo,);
            expect(await countPathObjects({ clonePath: notARepo, },),).toBe(NO_REV_LIST,);
          },
        }),
      ],
    }),

    describe({
      name: partialChurn.name,
      children: [
        it({
          name: 'counts path objects and tip files of a real repository',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const source = join(dir.path, 'source',);
            const dest = join(dir.path, 'dest',);
            makeRepo(source, COMMITS,);
            mkdirSync(dest,);
            const result = await partialChurn({
              dest,
              signal: AbortSignal.timeout(60_000,),
              url: `file://${source}`,
            },);
            expect(result,).not.toBe(NO_CHURN,);
            if (result === NO_CHURN)
              throw new Error('blobless churn probe yielded NO_CHURN',);
            expect(result.distinctPathObjects,).toBe(pathBearingLineCount(source,),);
            expect(result.tipFiles,).toBe(COMMITS,);
          },
          timeout: 60_000,
        }),

        it({
          name: 'returns NO_CHURN when the clone listing is empty',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const source = join(dir.path, 'unborn.git',);
            const dest = join(dir.path, 'dest',);
            makeUnbornBareRepo(source,);
            mkdirSync(dest,);
            const result = await partialChurn({
              dest,
              signal: AbortSignal.timeout(60_000,),
              url: `file://${source}`,
            },);
            expect(result,).toBe(NO_CHURN,);
          },
          timeout: 60_000,
        }),

        it({
          name: 'returns NO_CHURN when the blobless clone fails',
          fn: async ({ expect, }) => {
            using dir = disposableDir('gcs-partial-',);
            const dest = join(dir.path, 'dest',);
            mkdirSync(dest,);
            const result = await partialChurn({
              dest,
              signal: AbortSignal.timeout(60_000,),
              url: `file://${join(dir.path, 'missing',)}`,
            },);
            expect(result,).toBe(NO_CHURN,);
          },
          timeout: 60_000,
        }),
      ],
    }),
  ],
},);
