/**
 Reads the project lock for container builds. A missing file permits the caller to try a parent directory.
 Empty, malformed or inaccessible files must surface at the directory that owns them.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The only lock that supplies build arguments.
 */
export const LOCK_FILE_NAME = 'chromapm.lock.json';

/**
 Empty text is still a file. Keep absence distinct from a broken lock.
 */
export const NO_LOCK_IN_DIRECTORY: unique symbol = Symbol('chromapm.lock.json is absent from this directory');

/**
 Read a local lock, leaving the directory search to the caller.

 @param directory - folder to check

 @returns file contents, or {@link NO_LOCK_IN_DIRECTORY} if the file is absent

 @throws the filesystem error when the file cannot be read

 @example
 ```ts
 const contents = await readLockIn('/workspace',);
 ```
 */
export async function readLockIn(directory: string,): Promise<string | typeof NO_LOCK_IN_DIRECTORY> {
  try {
    return await readFile(
      join(
        directory,
        LOCK_FILE_NAME,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((Error.isError(error,)) && ('code' in error)
      && (error.code === 'ENOENT')) {
      return NO_LOCK_IN_DIRECTORY;
    }
    throw error;
  }
}
