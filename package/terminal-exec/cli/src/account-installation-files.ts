/**
 Reading and writing account files through sibling staging names.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  lstat,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ENTRY_ABSENT,
  FILE_ABSENT,
  MISSING_FILE_CODE,
} from './account-installation-constants.ts';
import type {
  EntryState,
  FileBytes,
} from './account-installation-types.ts';

/**
 Tagged logger for this module.
 */
const l = tagged({
  tag: 'account-installation-files',
  l: tagged({ tag: 'terminal-exec', },),
},);

/**
 Reports whether one caught error means the entry is absent.

 @param error - Value a filesystem call rejected with

 @returns `true` only for a missing entry

 @example
 ```ts
 isMissingEntry(Object.assign(new Error('absent'), { code: 'ENOENT' }));
 ```
 */
function isMissingEntry(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === MISSING_FILE_CODE);
}

/**
 Reads one path's metadata, treating a missing entry as absent.

 @param path - absolute path to inspect

 @returns metadata of the path, or {@link ENTRY_ABSENT}

 @throws when the path exists but cannot be inspected for another reason

 @example
 ```ts
 await lstatIfPresent('/home/example/.local/bin/terminal-exec');
 ```
 */
export async function lstatIfPresent(path: string,): Promise<EntryState> {
  try {
    return await lstat(path,);
  }
  catch (error) {
    if (isMissingEntry(error,)) {
      l.debug(`'${path}' is absent: ${caughtValueText(error,)}`,);
      return ENTRY_ABSENT;
    }
    throw error;
  }
}

/**
 Reads one path's bytes, treating a missing file as absent.

 @param path - absolute path to read

 @returns bytes of the file, or {@link FILE_ABSENT}

 @throws when the path exists but cannot be read for another reason

 @example
 ```ts
 await readFileIfPresent('/home/example/.local/bin/terminal-exec');
 ```
 */
export async function readFileIfPresent(path: string,): Promise<FileBytes> {
  try {
    return await readFile(path,);
  }
  catch (error) {
    if (isMissingEntry(error,)) {
      l.debug(`'${path}' has no bytes to read: ${caughtValueText(error,)}`,);
      return FILE_ABSENT;
    }
    throw error;
  }
}

/**
 Computes the lowercase SHA-256 digest of bytes.

 @param bytes - bytes or text to digest

 @returns hexadecimal SHA-256 digest

 @example
 ```ts
 sha256Of('hello');
 ```
 */
export function sha256Of(bytes: Uint8Array | string,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Writes a new module or manifest beside its target and renames it into place.

 The sibling temporary file shares the target's directory, so the rename
 replaces the target in one step and a reader never sees a half-written file.
 A failure removes the temporary file before rethrowing the original failure.

 @param directory - folder that holds the target

 @param name - target file name inside `directory`

 @param bytes - complete contents to write

 @param mode - permission bits of the target

 @throws when writing, setting the mode, or renaming fails

 @example
 ```ts
 await writeFileBeside({ directory, name: 'index.mjs', bytes, mode: 0o700 });
 ```
 */
export async function writeFileBeside({
  directory,
  name,
  bytes,
  mode,
}: {
  readonly directory: string;
  readonly name: string;
  readonly bytes: Uint8Array | string;
  readonly mode: number;
},): Promise<void> {
  /**
   Absolute path the rename publishes.
   */
  const target = join(
    directory,
    name,
  );
  /**
   Sibling staging name in the same folder and filesystem.
   */
  const temporary = join(
    directory,
    `.${name}.${String(process.pid,)}.new`,
  );
  try {
    await writeFile(
      temporary,
      bytes,
      { mode, },
    );
    await chmod(
      temporary,
      mode,
    );
    await rename(
      temporary,
      target,
    );
  }
  catch (error) {
    l.debug(`writing '${target}' failed: ${caughtValueText(error,)}`,);
    try {
      await rm(
        temporary,
        { force: true, },
      );
    }
    catch (cleanupError) {
      l.debug(`removing '${temporary}' failed: ${caughtValueText(cleanupError,)}`,);
    }
    throw error;
  }
}
