// Asynchronous file-system helpers shared by the IDE inspection scripts.
import { access } from 'node:fs/promises';

/**
 Whether a path exists, as the asynchronous replacement for `existsSync`.
 The only failures it treats as absence are a missing path and a path whose parent is not a directory.

 @param path - path to test

 @returns whether the path exists

 @example
 ```ts
 await pathExists('/etc/hosts'); // true
 ```
 */
export async function pathExists(path: string): Promise<boolean> {
  try {
    await access(path);
    return true;
  }
  catch (error) {
    if (Error.isError(error) && ('code' in error)
      && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'))) return false;
    throw error;
  }
}
