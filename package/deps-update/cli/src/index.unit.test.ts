/**
 Unit test for the entry point's failure message when pnpm never started, run as the real executable.

 @module
 */

import { spawnSync } from 'node:child_process';
import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join } from 'node:path';

import { scratchRoot } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Path of the entry executable.
 */
const indexPath = join(import.meta.dirname, 'index.ts');

/**
 Disposable empty directory to use as the child's search path.
 */
type EmptyPath = AsyncDisposable & {
  /**
   Absolute directory path.
   */
  readonly path: string;
};

/**
 Create an empty directory that removes itself when its `await using` scope ends.

 @returns disposable directory
 */
async function makeEmptyPath(): Promise<EmptyPath> {
  /**
   Fresh directory.
   */
  const path = await mkdtemp(join(scratchRoot(), 'deps-update-empty-path-',));
  return {
    path,
    [Symbol.asyncDispose]: async function removePath(): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: 'deps-update entry point',
  children: [
    it({
      name: 'names a pnpm that could not start instead of reporting a signal',
      fn: async () => {
        /**
         Empty search path so the pnpm spawn fails with ENOENT.
         */
        await using empty = await makeEmptyPath();
        /**
         Finished child running the real entry point.
         */
        const child = spawnSync(process.execPath, [indexPath], {
          cwd: empty.path,
          env: { ...process.env, PATH: empty.path },
          encoding: 'utf8',
        });
        /**
         Standard error with the thrown error message and stack.
         */
        const failureOutput = `${child.stdout}${child.stderr}`;
        expect(child.status,).toBe(1,);
        expect(failureOutput,).toContain('could not start pnpm');
        expect(failureOutput,).toContain('ENOENT');
        expect(failureOutput,).not.toContain('by signal');
        expect(failureOutput,).not.toContain("see pnpm's output above");
      },
    },),
  ],
},);
