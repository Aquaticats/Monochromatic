/**
 A snapshot of every file under a library folder: its name, size, modification time and content hash.

 The hidden music-player cache folder is either left out, for proving that opening a library wrote nothing
 among the music, or included, for proving that a restart changed nothing at all.

 @example
 ```ts
 import { snapshotLibraryFiles, } from './library-snapshot.ts';

 const before = await snapshotLibraryFiles({ folder: library, includeHidden: false, },);
 ```

 @packageDocumentation
 */

/* oxlint-disable eslint/no-await-in-loop -- Each look waits for the folder state that the previous pause let change. */


/* oxlint-disable no-restricted-syntax/no-nullish-union -- The cache-file decoder and probes mirror external file formats and Node APIs whose field readers return T or undefined for a shorter input. */


import { createHash, } from 'node:crypto';
import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Name of the hidden folder a library keeps its music-player cache in.
 */
export const CACHE_FOLDER_NAME = '.monochromatic-music-player';

/**
 One file under the library, named relative to the library root with `/` separators.
 */
export type LibraryFileSnapshot = {
  /**
   Why the content hash is kept: names, sizes and times alone would miss a same-size rewrite with a restored time.
   */
  readonly contentHash: string;
  readonly mtimeNs: string;
  readonly path: string;
  readonly size: string;
};

/**
 Hashes one file's bytes and reads its size and modification time.
 
 @param relative - path below the library root, with `/` separators
 
 @param absolute - same file on disk
 
 @returns the file's snapshot entry
 
 @example
 ```ts
 await snapshotOneFile({ relative: 'Album/01 One.wav', absolute: '/work/Album/01 One.wav', },);
 ```
 */
async function snapshotOneFile(
  {
    relative,
    absolute,
  }: {
    readonly absolute: string;
    readonly relative: string;
  },
): Promise<LibraryFileSnapshot> {
  /**
   File metadata with nanosecond modification time, which a millisecond Date would round away.
   */
  const metadata = await stat(
    absolute,
    { bigint: true, },
  );
  /**
   The file's whole content, hashed so a same-size change is seen.
   */
  const bytes = await readFile(absolute,);
  return {
    path: relative,
    size: metadata.size
      .toString(),
    mtimeNs: metadata.mtimeNs
      .toString(),
    contentHash: createHash('sha256',)
      .update(bytes,)
      .digest('hex',),
  };
}

/**
 Lists every file under a library folder with its bytes hash, size and modification time.
 
 @param folder - library folder to walk
 
 @param includeHidden - true to include the hidden music-player cache folder and its files
 
 @returns the files sorted by relative path
 
 @throws Error when the folder or one of its subfolders cannot be read
 
 @example
 ```ts
 const musicOnly = await snapshotLibraryFiles({ folder: '/work/library', includeHidden: false, },);
 ```
 */
export async function snapshotLibraryFiles(
  {
    folder,
    includeHidden,
  }: {
    readonly folder: string;
    readonly includeHidden: boolean;
  },
): Promise<readonly LibraryFileSnapshot[]> {
  /**
   Folders still to list, each with its path relative to the library root.
   */
  const pending: {
    readonly absolute: string;
    readonly relative: string
  }[] = [
    {
      absolute: folder,
      relative: '',
    },
  ];
  /**
   Files found so far.
   */
  const files: LibraryFileSnapshot[] = [];
  while (pending.length > 0) {
    /**
     Next folder to list; the stack pops its own entry and stops the walk when empty.
     */
    const current = pending.pop();
    if (current === undefined)
      break;
    /**
     Directory entries of the current folder.
     */
    const entries = await readdir(
      current.absolute,
      { withFileTypes: true, },
    );
    /**
     Snapshot of each file entry in this folder; directories are queued for their own listing.
     */
    const found = await Promise.all(entries.map(async function visit(entry,): Promise<LibraryFileSnapshot | undefined> {
      /**
       Path relative to the library root.
       */
      const relative = current.relative === '' ? entry.name : `${current.relative}/${entry.name}`;
      /**
       Absolute path on disk.
       */
      const absolute = join(
        current.absolute,
        entry.name,
      );
      if (entry.isDirectory()) {
        if (includeHidden || (current.relative !== '')
          || (entry.name !== CACHE_FOLDER_NAME))
          pending.push({
            absolute,
            relative,
          },);
        return undefined;
      }
      if (!entry.isFile())
        return undefined;
      return await snapshotOneFile({
        relative,
        absolute,
      },);
    },),);
    files.push(...found.filter(function isSnapshot(entry,): entry is LibraryFileSnapshot {
      return entry !== undefined;
    },),);
  }
  return files.toSorted(function byPath(
    left,
    right,
  ): number {
    return left.path
      .localeCompare(right.path,);
  },);
}
