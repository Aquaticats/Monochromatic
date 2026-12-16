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

await describe({
  name: 'deps-update entry point',
  children: [
    it({
      name: 'names a pnpm that could not start instead of reporting a signal',
      fn: async () => {
        /**
         Empty search path so the pnpm spawn fails with ENOENT.
         */
        const emptyPath = await mkdtemp(join(scratchRoot(), 'deps-update-empty-path-',));
        try {
          /**
           Finished child running the real entry point.
           */
          const child = spawnSync(process.execPath, [indexPath], {
            cwd: emptyPath,
            env: { ...process.env, PATH: emptyPath },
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
        }
        finally {
          await rm(emptyPath, { recursive: true, force: true, },);
        }
      },
    },),
  ],
},);
