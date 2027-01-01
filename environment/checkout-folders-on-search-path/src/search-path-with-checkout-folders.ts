/**
 Reads the folder list a checkout carries and builds the search path a program gives its child processes: the checkout's
 folders first in the list's order, then the inherited entries, each entry once.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

//region Constants

/**
 Checkout-relative path of the folder list `chromapm install` writes.
 */
export const CHECKOUT_FOLDER_LIST_RELATIVE_PATH = '.chromapm/environment.list';

/**
 Command that writes a checkout's folder list.
 */
export const CHECKOUT_FOLDERS_INSTALL_COMMAND = 'pants --no-pantsd run //:chromapm.install';

//endregion Constants

//region Building the path

/**
 Whether a failed file system call reports that the path is absent.

 @param error - value a file system call rejected with

 @returns true when the path or one of its folders is absent

 @example
 ```ts
 isMissingPathError(Object.assign(new Error('missing'), { code: 'ENOENT' })); // true
 ```
 */
function isMissingPathError(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'));
}

/**
 Whether a path holds a folder.

 @param path - absolute path to inspect

 @returns true when the path is an existing folder

 @throws Error when the path cannot be inspected for a reason other than being absent

 @example
 ```ts
 await isFolder('/repo/node_modules/.bin'); // true when the folder is there
 ```
 */
async function isFolder(path: string,): Promise<boolean> {
  try {
    /**
     What the path holds.
     */
    const info = await stat(path,);
    return info.isDirectory();
  }
  catch (error) {
    if (isMissingPathError(error,))
      return false;
    throw error;
  }
}

/**
 Whether a list line names a folder inside the checkout, passing over the lines the shell hooks pass over.

 @param line - one line of the folder list

 @returns true when the line names a checkout-relative folder

 @example
 ```ts
 isCheckoutFolderLine('package/a/core'); // true
 isCheckoutFolderLine('../outside'); // false
 ```
 */
function isCheckoutFolderLine(line: string,): boolean {
  if ((line === '') || line.startsWith('#',))
    return false;
  if (line.includes(':',)
    || line.includes('\0',)
    || line.includes('\r',))
    return false;
  if (line.startsWith('/',))
    return false;
  return !((line === '.')
    || (line === '..')
    || line.startsWith('./',)
    || line.startsWith('../',)
    || line.endsWith('/.',)
    || line.endsWith('/..',)
    || line.includes('/./',)
    || line.includes('/../',));
}

/**
 Reads the checkout's folder list.

 @param checkout - absolute path of the checkout whose list to read

 @returns the list's lines

 @throws Error when the list is missing or cannot be read

 @example
 ```ts
 await linesOfCheckoutFolderList('/repo');
 ```
 */
async function linesOfCheckoutFolderList(checkout: string,): Promise<readonly string[]> {
  /**
   Path of the checkout's folder list.
   */
  const file = join(
    checkout,
    CHECKOUT_FOLDER_LIST_RELATIVE_PATH,
  );
  try {
    return (await readFile(
      file,
      'utf8',
    )).split('\n',);
  }
  catch (error) {
    if (isMissingPathError(error,)) {
      throw new Error(
        `the checkout ${checkout} has no folders list ${file}: it was not installed with a chromapm that writes it; `
          + `run \`${CHECKOUT_FOLDERS_INSTALL_COMMAND}\` in it`,
        { cause: error, },
      );
    }
    throw error;
  }
}

/**
 Builds a search path from a checkout's folder list and an inherited search path.

 @param checkout - checkout whose list leads the path

 @param searchPath - search path the process inherited

 @returns the search path string

 @throws Error when the checkout has no folder list or the list cannot be read

 @example
 ```ts
 await searchPathWithCheckoutFolders({ checkout: '/repo', searchPath: '/usr/bin:/bin', });
 ```
 */
export async function searchPathWithCheckoutFolders({
  checkout,
  searchPath = '',
}: {
  readonly checkout: string;
  readonly searchPath?: string;
},): Promise<string> {
  /**
   Unique search path entries in their final order.
   */
  const entries = new Map<string, string>();
  /**
   Checkout folders named by the list, once each, in list order.
   */
  const candidates = new Map<string, string>();
  for (const line of await linesOfCheckoutFolderList(checkout,)) {
    if (!isCheckoutFolderLine(line,))
      continue;
    /**
     Absolute folder in the checkout.
     */
    const absolute = join(
      checkout,
      line,
    );
    if (!candidates.has(absolute,))
      candidates.set(
        absolute,
        absolute,
      );
  }
  /**
   Each candidate folder with whether the checkout holds it.
   */
  const folders = await Promise.all([...candidates.keys(),].map(async function folderOf(folder,) {
    return {
      folder,
      present: await isFolder(folder,),
    };
  },),);
  for (const {
    folder,
    present,
  } of folders) {
    if (present)
      entries.set(
        folder,
        folder,
      );
  }
  if (searchPath !== '') {
    for (const entry of searchPath.split(delimiter,)) {
      if (!entries.has(entry,))
        entries.set(
          entry,
          entry,
        );
    }
  }
  return [...entries.values(),].join(delimiter,);
}

//endregion Building the path
