/**
 Check a missing lock, an empty file and an unreadable file in real directories.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  LOCK_FILE_NAME,
  NO_LOCK_IN_DIRECTORY,
  readLockIn,
} from '../dist/final/node/index.mjs';

/**
 Creates a disposable directory that is removed when the `await using` binding ends.

 @returns the directory path and its disposer
 */
async function createScratchDirectory(): Promise<{ readonly path: string; [Symbol.asyncDispose]: () => Promise<void>; }> {
  /**
   Disposable directory under the repository's scratch root.
   */
  const path = await mkdtemp(join(scratchRoot(), 'reading-the-lock-file-',),);
  return {
    path,
    [Symbol.asyncDispose]: async function cleanup() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: 'reading the chromapm lock',
  children: [
    it({
      name: 'distinguishes a missing file from an empty file',
      fn: async () => {
        await using directory = await createScratchDirectory();
        expect(await readLockIn(directory.path,),).toBe(NO_LOCK_IN_DIRECTORY,);
        await writeFile(join(directory.path, LOCK_FILE_NAME,), '',);
        expect(await readLockIn(directory.path,),).toBe('',);
      },
    },),
    it({
      name: 'refuses a directory at the lock path',
      fn: async () => {
        await using directory = await createScratchDirectory();
        await mkdir(join(directory.path, LOCK_FILE_NAME,),);
        await expect(readLockIn(directory.path,),).rejects.toHaveProperty('code', 'EISDIR',);
      },
    },),
  ],
},);
