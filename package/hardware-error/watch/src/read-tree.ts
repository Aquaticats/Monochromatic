// The one way every reader touches a machine's files, so a test can hand the readers a recorded host
// instead of this one.

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { NUMBER_TOKEN, } from './classify-patterns.ts';
import {
  DENIED,
  found,
  isDenied,
  isMissingFile,
  NOT_FOUND,
  type Found,
} from './found.ts';

/**
 One directory entry, as a reader needs it: a name and whether it can be walked.
 */
export type TreeEntry = {
  /**
   Name of the entry inside its folder.
   */
  readonly name: string;
  /**
   Whether the entry is a folder.
   */
  readonly isDirectory: boolean;
};

/**
 Reading a host's files: three questions, so a fixture host can answer them from a record.
 */
export type TreeReader = {
  /**
   Whether a path exists and may be read.
   */
  readonly exists: (path: string) => Promise<boolean>;
  /**
   The whole text of a file, or the absence when it cannot be read.
   */
  readonly read: (path: string) => Promise<Found<string>>;
  /**
   The entries of a folder, sorted by name, or the absence when the folder cannot be listed.
   */
  readonly list: (path: string) => Promise<Found<readonly TreeEntry[]>>;
};

/**
 Reads this machine's files through `node:fs/promises`.
 
 @returns the live reader

 @example
 ```ts
 await liveTree().exists('/proc/interrupts',); // true
 ```
 */
export function liveTree(): TreeReader {
  return {
    exists: liveExists,
    read: liveRead,
    list: liveList,
  };
}

/**
 Whether a path may be read, whether it is a file or a folder.
 
 @param path - the path to test
 
 @returns true when a file read or a folder listing succeeds

 @example
 ```ts
 await liveExists('/sys/fs/pstore',);
 ```
 */
async function liveExists(path: string,): Promise<boolean> {
  /**
   The path read as a file, when it is one.
   */
  const text = await liveRead(path,);
  if (text.found) return true;
  /**
   The path read as a folder, when it is one.
   */
  const entries = await liveList(path,);
  return entries.found;
}

/**
 Reads a whole file as text.
 
 @param path - the file to read
 
 @returns the text, or the absence when the file cannot be read

 @example
 ```ts
 await liveRead('/proc/sys/kernel/random/boot_id',);
 ```
 */
async function liveRead(path: string,): Promise<Found<string>> {
  try {
    return found(await readFile(
      path,
      'utf8',
    ),);
  } catch (error) {
    // A file this account may not read and a file that is not there are different facts, and the
    // start's inventory names which one it was, so the refusal is carried out to the caller.
    if (isDenied(error,)) return DENIED;
    if (isMissingFile(error,)) return NOT_FOUND;
    return NOT_FOUND;
  }
}

/**
 Lists a folder's entries, sorted by name.
 
 @param path - the folder to list
 
 @returns its entries, or the absence when the folder cannot be listed

 @example
 ```ts
 await liveList('/sys/bus/pci/devices',);
 ```
 */
async function liveList(path: string,): Promise<Found<readonly TreeEntry[]>> {
  try {
    /**
     The folder's entries, as the operating system lists them.
     */
    const entries = await readdir(
      path,
      { withFileTypes: true, },
    );
    return found(entries.map(function toEntry(entry,): TreeEntry {
      return {
        name: entry.name,
        isDirectory: entry.isDirectory(),
      };
    },)
      .toSorted(function byName(
        left: TreeEntry,
        right: TreeEntry,
      ): number {
        return left.name < right.name ? -1 : left.name > right.name ? 1 : 0;
      },),);
  } catch (error) {
    // A folder that is not there and a folder this account may not list are different facts for the
    // start's inventory, so the refusal is carried out to the caller.
    if (isDenied(error,)) return DENIED;
    if (isMissingFile(error,)) return NOT_FOUND;
    return NOT_FOUND;
  }
}

/**
 The number a file holds, or the absence when it holds none.
 The kernel prints a sysfs number with a trailing newline, and a mask in hex; the caller chooses the base.
 
 @param text - the file's text
 
 @param base - radix to read the number in
 
 @returns the number, or the absence when the text is not one number

 @example
 ```ts
 readNumber({ text: '300\n', base: 16, },); // { found: true, value: 768 }
 ```
 */
export function readNumber({
  text,
  base,
}: Readonly<{
  text: string;
  base: number;
}>): Found<number> {
  /**
   The file's text without its trailing newline.
   */
  const trimmed = text.trim();
  if (!NUMBER_TOKEN.test(trimmed,)) return NOT_FOUND;
  /**
   The number the text holds, read in the base the caller chose.
   */
  const value = Number.parseInt(
    trimmed,
    base,
  );
  return Number.isFinite(value,) ? found(value,) : NOT_FOUND;
}

/**
 The entries a folder listing gave, or an empty list when the folder could not be listed.
 
 @param listed - one folder listing's result
 
 @returns its entries, or an empty list

 @example
 ```ts
 entriesOf(await tree.list('/sys/bus/pci/devices',),);
 ```
 */
export function entriesOf(listed: Found<readonly TreeEntry[]>,): readonly TreeEntry[] {
  return listed.found ? listed.value : [];
}
