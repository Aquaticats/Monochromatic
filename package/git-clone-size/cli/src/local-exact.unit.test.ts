/**
 Tests the exact local pack-objects path against real throwaway repositories,
 validating the full size against a reference bare clone.
 
 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdtempSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { join, } from 'node:path';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  countObjectsSizePack,
  localExact,
  isMeasured,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

/**
 Sums the byte size of every `*.pack` file under a repo's pack directory,
 the transfer-pack basis (excludes the client-generated `.idx`).
 
 @param gitDir - bare git directory
 
 @returns total pack-file bytes
 */
function packBytes(gitDir: string): number {
  const packDir = join(gitDir, 'objects', 'pack');
  return readdirSync(packDir)
    .filter((name) => name.endsWith('.pack'))
    .reduce((total, name) => total + statSync(join(packDir, name)).size, 0);
}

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
      rmSync(path, { recursive: true, force: true, });
    },
  };
}

/**
 Creates a self-cleaning throwaway git repo with `commits` explicit-pathspec
 commits (satisfying the repo's commit-only enforcement guard).
 
 @param commits - number of commits to create
 
 @returns disposable repository handle
 */
function makeRepo(commits: number): DisposableDir {
  const dir = disposableDir('gcs-fixture-');
  execFileSync(standingGitProgram, ['init', '-q', dir.path,], { env: fixtureGitEnvironment(), },);
  execFileSync(standingGitProgram, ['-C', dir.path, 'config', 'user.email', 't@t.t',], { env: fixtureGitEnvironment(), },);
  execFileSync(standingGitProgram, ['-C', dir.path, 'config', 'user.name', 't',], { env: fixtureGitEnvironment(), },);
  for (let i = 0; i < commits; i += 1) {
    const file = `file${String(i)}.txt`;
    writeFileSync(join(dir.path, file), `content of file ${String(i)} with some bytes to pack\n`);
    execFileSync(standingGitProgram, ['-C', dir.path, 'add', file,], { env: fixtureGitEnvironment(), },);
    execFileSync(standingGitProgram, ['-C', dir.path, 'commit', '-q', '-m', `commit ${String(i)}`, file,], { env: fixtureGitEnvironment(), },);
  }
  return dir;
}

await describe({
  name: localExact.name,
  children: [
    it({
      name: 'measures an exact full/shallow size with very high confidence',
      fn: async ({ expect, }) => {
        using repo = makeRepo(6);
        const result = await localExact({ path: repo.path, });
        const fullBytes = nonNullishOrThrow(result.fullBytes,);
        const shallowBytes = nonNullishOrThrow(result.shallowBytes,);
        expect(result.confidence).toBe('very high');
        expect(fullBytes).toBeGreaterThan(0);
        expect(shallowBytes).toBeGreaterThan(0);
        expect(fullBytes).toBeGreaterThanOrEqual(shallowBytes);
      },
    }),

    it({
      name: 'matches a reference bare clone objects size within a small band',
      fn: async ({ expect, }) => {
        using repo = makeRepo(8);
        using refParent = disposableDir('gcs-ref-');
        const reference = join(refParent.path, 'ref.git');
        const result = await localExact({ path: repo.path, });
        const fullBytes = nonNullishOrThrow(result.fullBytes,);
        execFileSync(standingGitProgram, ['clone', '--bare', '-q', `file://${repo.path}`, reference,], { env: fixtureGitEnvironment(), },);
        execFileSync(standingGitProgram, ['-C', reference, 'repack', '-adq',], { env: fixtureGitEnvironment(), },);
        const ratio = fullBytes / packBytes(reference);
        expect(ratio).toBeGreaterThan(0.8);
        expect(ratio).toBeLessThan(1.25);
      },
    }),

    it({
      name: 'never rejects on an unborn HEAD, omitting the unmeasurable shallow tip',
      fn: async ({ expect, }) => {
        using repo = disposableDir('gcs-unborn-');
        execFileSync(standingGitProgram, ['init', '-q', repo.path,], { env: fixtureGitEnvironment(), },);
        const result = await localExact({ path: repo.path, });
        const fullBytes = nonNullishOrThrow(result.fullBytes,);
        expect(result.shallowBytes).toBeUndefined();
        expect(fullBytes).toBeGreaterThanOrEqual(0);
        expect(fullBytes).toBeLessThan(1_024);
      },
    }),
  ],
});

await describe({
  name: countObjectsSizePack.name,
  children: [
    it({
      name: 'returns a non-negative packed size',
      fn: async ({ expect, }) => {
        using repo = makeRepo(3);
        execFileSync(standingGitProgram, ['-C', repo.path, 'repack', '-adq',], { env: fixtureGitEnvironment(), },);
        const bytes = await countObjectsSizePack({ path: repo.path, });
        expect(isMeasured(bytes,) && (bytes >= 0)).toBe(true);
      },
    }),
  ],
});
