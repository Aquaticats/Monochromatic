/**
 Puts a folder's files over another folder's by renames, and removes what was not put there.
 A name a reader opens in the target then always holds one whole file, the old one or the new one.

 @module
 */

import type {
  Dirent,
  Stats,
} from 'node:fs';
import {
  lstat,
  mkdir,
  readdir,
  rename,
  rm,
  rmdir,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';

import { isDirectoryStillUsedOrGone, } from './is-directory-still-used-or-gone.ts';

//region Listing

/**
 A folder's files and folders, named from the folder, with `/` between parts.
 */
export type FolderContents = {
  readonly files: readonly string[];
  readonly folders: readonly string[];
};

/**
 What a listing reports for a folder that is not there.
 */
const NOT_THERE_CODES: ReadonlySet<string> = new Set(['ENOENT',],);

/**
 The entries of a folder, or none for a folder that is not there.

 @param folder - folder to read

 @returns its entries

 @throws Error when a folder that is there cannot be read
 */
async function entriesIfThere(folder: string,): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (errorCodeIn({
      error,
      codes: NOT_THERE_CODES,
    },)) return [];
    throw error;
  }
}

/**
 Every file and folder of a folder, at any depth.

 A folder that is not there holds nothing: a second build of the same output may remove one while this one reads.

 @param folder - folder to read

 @param prefix - what the names start with, empty for the folder itself

 @returns names of the files and of the folders

 @throws Error when a folder that is there cannot be read

 @example
 ```ts
 const { files } = await filesAndFoldersOf({ folder: 'dist' });
 ```
 */
export async function filesAndFoldersOf({
  folder,
  prefix = '',
}: {
  readonly folder: string;
  readonly prefix?: string;
},): Promise<FolderContents> {
  /**
   Entries of this folder.
   */
  const entries = await entriesIfThere(folder,);
  /**
   Each entry's name, with what it holds when it is a folder.
   */
  const read = await Promise.all(entries.map(async function withContents(entry,): Promise<{
    readonly name: string;
    readonly held?: FolderContents;
  }> {
    /**
     Name from the folder the reading started at.
     */
    const name = prefix === '' ? entry.name : `${prefix}/${entry.name}`;
    if (!entry.isDirectory()) return { name, };
    return {
      name,
      held: await filesAndFoldersOf({
        folder: join(
          folder,
          entry.name,
        ),
        prefix: name,
      },),
    };
  },),);
  return {
    files: read.flatMap(function filesUnder({
      name,
      held,
    },): readonly string[] {
      return held === undefined ? [name,] : held.files;
    },),
    folders: read.flatMap(function foldersUnder({
      name,
      held,
    },): readonly string[] {
      return held === undefined
        ? []
        : [
          name,
          ...held.folders,
        ];
    },),
  };
}

//endregion Listing

//region Moving

/**
 What making a folder or renaming onto a name reports when something of another kind stands there.
 */
const IN_THE_WAY_CODES: ReadonlySet<string> = new Set([
  'EEXIST',
  'EISDIR',
  'ENOTDIR',
  'ENOTEMPTY',
],);

/**
 Says that nothing stands at a path.
 */
const NOTHING_THERE: unique symbol = Symbol('nothing stands at this path',);

/**
 What stands at a path, a link counted as itself.

 @param path - path asked about

 @returns what is there, or nothing

 @throws Error when the path cannot be looked at
 */
async function statIfThere(path: string,): Promise<Stats | typeof NOTHING_THERE> {
  try {
    return await lstat(path,);
  }
  catch (error) {
    if (errorCodeIn({
      error,
      codes: NOT_THERE_CODES,
    },)) return NOTHING_THERE;
    throw error;
  }
}

/**
 Remove what an earlier build left standing where this one needs something of another kind: a file where a folder
 belongs, or a folder where a file belongs.

 @param into - folder the files are moved into

 @param name - file that could not be moved, named from that folder
 */
async function makeRoomFor({
  into,
  name,
}: {
  readonly into: string;
  readonly name: string;
},): Promise<void> {
  /**
   Parts of the name, each but the last a folder.
   */
  const parts = name.split('/',);
  for (const [at,] of parts.entries()) {
    /**
     Path down to this part.
     */
    const path = join(
      into,
      ...parts.slice(
        0,
        at + 1,
      ),
    );
    /**
     What is there now.
     */
    // oxlint-disable-next-line no-await-in-loop -- each part is looked at only after the one above it is a folder
    const there = await statIfThere(path,);
    if (there === NOTHING_THERE) return;
    /**
     Whether this part is the file itself.
     */
    const isTheFile = at === (parts.length - 1);
    if (there.isDirectory() === isTheFile) {
      // oxlint-disable-next-line no-await-in-loop -- what stands in the way goes before the parts below are looked at
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
      return;
    }
  }
}

/**
 Make one folder of the target, leaving it to the move to deal with something else standing there.

 @param folder - folder

 @throws Error when the folder cannot be made for another reason
 */
async function makeFolderUnlessInTheWay(folder: string,): Promise<void> {
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
  }
  catch (error) {
    if (!errorCodeIn({
      error,
      codes: IN_THE_WAY_CODES,
    },)) throw error;
  }
}
/**
 Rename files of one folder to the same names in another, those said to be last after all the others.

 So a reader that opens a file moved last finds the files it names already in place.

 @param from - folder the files are in

 @param into - folder they belong in, on the same filesystem

 @param names - files to move, named from `from`

 @param movedLast - whether a file is moved only after the others are

 @throws Error when a file cannot be renamed into place, leaving the files not yet moved as they were

 @example
 ```ts
 await moveFilesIntoPlace({ from: '.dist.building-1-x', into: 'dist', names: ['a.css', 'a.html'], movedLast: (name) => name.endsWith('.html') });
 ```
 */
export async function moveFilesIntoPlace({
  from,
  into,
  names,
  movedLast,
}: {
  readonly from: string;
  readonly into: string;
  readonly names: readonly string[];
  readonly movedLast: (name: string,) => boolean;
},): Promise<void> {
  await mkdir(
    into,
    { recursive: true, },
  );
  /**
   Rename one file into place.

   @param name - file, named from the folder it is in
   */
  async function move(name: string,): Promise<void> {
    await rename(
      join(
        from,
        name,
      ),
      join(
        into,
        name,
      ),
    );
  }
  /**
   Move files side by side, then, one at a time, those that met something of another kind in their way.

   Each folder is made once, not once for every file in it: a built site holds thousands of files in few folders.

   @param group - files to move
   */
  async function moveAll(group: readonly string[],): Promise<void> {
    await Promise.all([...new Set(group.map(function folderOf(name: string,): string {
      return dirname(join(
        into,
        name,
      ),);
    },),),].map(makeFolderUnlessInTheWay,),);
    /**
     Files that met something in their way.
     */
    const blocked: string[] = [];
    await Promise.all(group.map(async function moveOrNote(name: string,): Promise<void> {
      try {
        await move(name,);
      }
      catch (error) {
        if (!errorCodeIn({
          error,
          codes: IN_THE_WAY_CODES,
        },)) throw error;
        blocked.push(name,);
      }
    },),);
    for (const name of blocked) {
      // oxlint-disable-next-line no-await-in-loop -- two files can meet the same thing in their way, so one is cleared at a time
      await makeRoomFor({
        into,
        name,
      },);
      // oxlint-disable-next-line no-await-in-loop -- its folder can be made once its way is clear
      await mkdir(
        dirname(join(
          into,
          name,
        ),),
        { recursive: true, },
      );
      // oxlint-disable-next-line no-await-in-loop -- the file moves as soon as its folder is there
      await move(name,);
    }
  }
  await moveAll(names.filter(function movesFirst(name: string,): boolean {
    return !movedLast(name,);
  },),);
  await moveAll(names.filter(function movesLast(name: string,): boolean {
    return movedLast(name,);
  },),);
}

//endregion Moving

//region Removing

/**
 How many parts a name has.

 @param name - name with `/` between its parts

 @returns the number of parts
 */
function depthOf(name: string,): number {
  return name.split('/',)
    .length;
}

/**
 Says that nothing of a folder is left alone.

 @returns false

 @example
 ```ts
 nothingLeftAlone(); // false
 ```
 */
export function nothingLeftAlone(): boolean {
  return false;
}

/**
 Remove every file of a folder that is not among those kept, then every folder left empty.

 A second build of the same output may be removing the same things, so what is already gone is no failure.

 @param folder - folder to clear of what is not kept

 @param kept - files that stay, named from that folder

 @param leftAlone - whether a file or folder, named from that folder, is not this build's to remove

 @example
 ```ts
 await removeFilesNotKept({ folder: 'dist', kept: new Set(['index.html']) });
 ```
 */
export async function removeFilesNotKept({
  folder,
  kept,
  leftAlone = nothingLeftAlone,
}: {
  readonly folder: string;
  readonly kept: ReadonlySet<string>;
  readonly leftAlone?: (name: string,) => boolean;
},): Promise<void> {
  /**
   What the folder holds now.
   */
  const {
    files,
    folders,
  } = await filesAndFoldersOf({ folder, },);
  await Promise.all(files.filter(function isNotKept(name: string,): boolean {
    return (!kept.has(name,)) && (!leftAlone(name,));
  },)
    .map(async function removeFile(name: string,): Promise<void> {
      await rm(
        join(
          folder,
          name,
        ),
        { force: true, },
      );
    },),);
  /**
   Folders this build may remove when they hold nothing.
   */
  const removable = folders.filter(function isTheBuilds(name: string,): boolean {
    return !leftAlone(name,);
  },);
  /**
   How deep each of those is, deepest first, each depth once.
   */
  const depths = [...new Set(removable.map(depthOf,),),].toSorted(function deepestFirst(
    one: number,
    another: number,
  ): number {
    return another - one;
  },);
  for (const depth of depths) {
    // A depth is removed only after the deeper one is, so a folder goes after the folders inside it.
    // oxlint-disable-next-line no-await-in-loop -- one depth at a time
    await Promise.all(removable.filter(function isAtThisDepth(name: string,): boolean {
      return depthOf(name,) === depth;
    },)
      .map(async function removeIfEmpty(name: string,): Promise<void> {
        try {
          await rmdir(join(
            folder,
            name,
          ),);
        }
        catch (error) {
          // A folder this build still fills, or one another build removed meanwhile, is left.
          if (!isDirectoryStillUsedOrGone({ error, },)) throw error;
        }
      },),);
  }
}

//endregion Removing
