/**
 Reading the toolchain lock: the names it stands under, the read that tries them in order, and the sentinel that answers a
 directory holding neither.

 Rationale: the tool that writes this lock was renamed from `mpm-shadow` to `chromapm`, so the files it owns moved from
 `toolchain.*` to `chromapm.*` (`doc/handover/cli-git-rust-implementation.md`, section "Move away from Meta Package
 Manager"). A checkout, and an install, that a release older than the rename wrote still holds `toolchain.lock.json`, so
 the names live here in the order they are read, and no reader spells one itself.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The lock's file names: the one the renamed tool writes, then the one an install older than the rename left.

 A directory that holds both is answered by the first name, because the current file is the state the renamed tool wrote.
 */
export const LOCK_FILE_NAMES = [
  'chromapm.lock.json',
  'toolchain.lock.json',
] as const;

/**
 A lock read from a directory: the name it stood under and its text.
 */
export type LockInDirectory = {
  /**
   Name of the file the lock was read from
   */
  readonly lockFileName: string;
  /**
   The file's text
   */
  readonly lockText: string;
};

/**
 Answers that a directory holds the lock under none of its names, distinct from every value a read answers.

 A symbol rather than `undefined` traveling onward, so a caller cannot mistake a directory that holds no lock for a value
 that is simply absent.
 */
export const NO_LOCK_IN_DIRECTORY: unique symbol = Symbol('neither lock file name stands in this directory');

/**
 Reads the lock in one directory, under the first of its names that stands there.

 @param directory - directory that may hold a lock

 @returns the name the lock stands under and its text, or {@link NO_LOCK_IN_DIRECTORY} when the directory holds neither name

 @throws the read's own error when a lock is there and cannot be read, rather than falling through to the other name

 @example
 ```ts
 await readLockIn('/repo',);
 // { lockFileName: 'chromapm.lock.json', lockText: '{"schemaVersion":1,...}' }
 ```
 */
export async function readLockIn(directory: string,): Promise<LockInDirectory | typeof NO_LOCK_IN_DIRECTORY> {
  for (const lockFileName of LOCK_FILE_NAMES) {
    try {
      /* oxlint-disable no-await-in-loop -- sequential by intent: the first name that stands answers, and a file that is there and cannot be read refuses rather than passing to the other name */
      /**
       The lock's text, read under one name.
       */
      const lockText = await readFile(
        join(
          directory,
          lockFileName,
        ),
        'utf8',
      );
      /* oxlint-enable no-await-in-loop */
      return {
        lockFileName,
        lockText,
      };
    }
    catch (error) {
      if (((Error.isError(error,)) && ('code' in error))
        && (error.code === 'ENOENT')) {
        continue;
      }
      throw error;
    }
  }
  return NO_LOCK_IN_DIRECTORY;
}
