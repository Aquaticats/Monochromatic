/**
 Tests for `LOCK_FILE_NAMES` and `readLockIn`, the one place the two file names of the toolchain lock are spelled and the
 one read that tries them in order.
 Lock files are written into disposable directories, so no test reads the repository's own lock.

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
  LOCK_FILE_NAMES,
  NO_LOCK_IN_DIRECTORY,
  readLockIn,
  type LockInDirectory,
} from '../dist/final/node/index.mjs';

/**
 Lock text the fixture directory holds under the current file name.
 */
const FIXTURE_LOCK_TEXT = '{"tools":{}}';

/**
 Lock text the fixture directory holds under the file name an install older than the rename left, distinct from
 {@link FIXTURE_LOCK_TEXT} so a read can say which name answered.
 */
const FIXTURE_OLDER_LOCK_TEXT = '{"tools":{"rust":{"version":"nightly-2000-01-02"}}}';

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

/**
 Answers the lock a read found, failing the test body when it answered that the directory holds none.

 @param found - value the read answered

 @returns the lock, with its name and text reachable
 */
function lockOrThrow(found: LockInDirectory | typeof NO_LOCK_IN_DIRECTORY,): LockInDirectory {
  if (found === NO_LOCK_IN_DIRECTORY) {
    throw new Error('the read answered that the directory holds no lock',);
  }
  return found;
}

await describe({
  name: 'reading the lock file',
  children: [
    describe({
      name: 'LOCK_FILE_NAMES',
      children: [
        it({
          name: 'names the file the renamed tool writes first',
          fn: async () => {
            expect(LOCK_FILE_NAMES[0],).toBe('chromapm.lock.json',);
          },
        },),
        it({
          name: 'names the file an install older than the rename left second',
          fn: async () => {
            expect(LOCK_FILE_NAMES[1],).toBe('toolchain.lock.json',);
          },
        },),
        it({
          name: 'lists those two names and no third',
          fn: async () => {
            expect(LOCK_FILE_NAMES,).toHaveLength(2,);
          },
        },),
      ],
    },),
    describe({
      name: readLockIn.name,
      children: [
        it({
          name: 'reads the current file name when the directory holds it',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), FIXTURE_LOCK_TEXT,);
            /**
             The lock the read found.
             */
            const found = lockOrThrow(await readLockIn(directory.path,),);
            expect(found.lockFileName,).toBe(LOCK_FILE_NAMES[0],);
            expect(found.lockText,).toBe(FIXTURE_LOCK_TEXT,);
          },
        },),
        it({
          name: 'reads the older file name when the current one stands nowhere in the directory',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_OLDER_LOCK_TEXT,);
            /**
             The lock the read found.
             */
            const found = lockOrThrow(await readLockIn(directory.path,),);
            expect(found.lockFileName,).toBe(LOCK_FILE_NAMES[1],);
            expect(found.lockText,).toBe(FIXTURE_OLDER_LOCK_TEXT,);
          },
        },),
        it({
          name: 'reads the current file name when the directory holds both names',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), FIXTURE_LOCK_TEXT,);
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_OLDER_LOCK_TEXT,);
            /**
             The lock the read found.
             */
            const found = lockOrThrow(await readLockIn(directory.path,),);
            expect(found.lockFileName,).toBe(LOCK_FILE_NAMES[0],);
            expect(found.lockText,).toBe(FIXTURE_LOCK_TEXT,);
          },
        },),
        it({
          name: 'answers that the directory holds no lock when neither name stands there',
          fn: async () => {
            await using directory = await createScratchDirectory();
            expect(await readLockIn(directory.path,),).toBe(NO_LOCK_IN_DIRECTORY,);
          },
        },),
        it({
          name: 'refuses a directory standing where the current name is, instead of reading the older lock beside it',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await mkdir(join(directory.path, LOCK_FILE_NAMES[0],),);
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_OLDER_LOCK_TEXT,);
            await expect(readLockIn(directory.path,),).rejects.toHaveProperty('code', 'EISDIR',);
          },
        },),
      ],
    },),
  ],
},);
