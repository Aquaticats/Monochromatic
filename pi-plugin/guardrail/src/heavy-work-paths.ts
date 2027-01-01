/**
 Folders a heavy command names: where it starts, and the repository it stands in.

 @module
 */

import {
  dirname,
  join,
  resolve,
} from 'node:path';

import type { HeavyWorkFiles, } from './heavy-work-types.ts';

//region Paths

/**
 Sentinel for a folder that stands in no checkout with the marker asked for.
 */
const NO_ROOT: unique symbol = Symbol('walking up to / found no folder holding the marker',);

/**
 Reads the folder a word names.

 @param word - path as the command spells it

 @param cwd - folder a relative path starts at

 @param home - folder a leading `~` names

 @returns the absolute folder

 @example
 ```ts
 folderOfWord({ word: '~/x', cwd: '/a', home: '/home/me' }); // '/home/me/x'
 ```
 */
function folderOfWord({
  word,
  cwd,
  home,
}: {
  readonly word: string;
  readonly cwd: string;
  readonly home: string;
},): string {
  if (word === '~')
    return home;
  if (word.startsWith('~/',)) {
    return resolve(
      home,
      word.slice('~/'.length,),
    );
  }
  return resolve(
    cwd,
    word,
  );
}

/**
 Lists a folder and every folder above it, the nearest first.

 @param folder - folder the list starts at

 @returns folders up to the top of the file system

 @example
 ```ts
 foldersUpFrom('/a/b'); // ['/a/b', '/a', '/']
 ```
 */
function foldersUpFrom(folder: string,): readonly string[] {
  /**
   Folders found so far.
   */
  const folders = [folder,];
  for (let current = folder; dirname(current,) !== current; current = dirname(current,))
    folders.push(dirname(current,),);
  return folders;
}

/**
 Finds the nearest folder at or above a folder that holds a marker entry.

 @param folder - folder the walk starts at

 @param marker - entry name, such as `.git`

 @param files - file system questions

 @returns that folder, or {@link NO_ROOT}

 @example
 ```ts
 await rootHolding({ folder: '/repo/package/x', marker: '.git', files }); // '/repo'
 ```
 */
async function rootHolding({
  folder,
  marker,
  files,
}: {
  readonly folder: string;
  readonly marker: string;
  readonly files: HeavyWorkFiles;
},): Promise<string | typeof NO_ROOT> {
  /**
   Candidates, the nearest first.
   */
  const folders = foldersUpFrom(folder,);
  /**
   Whether each holds the marker, asked together.
   */
  const holds = await Promise.all(folders.map(async function holdsMarker(candidate,) {
    return await files.exists(join(
      candidate,
      marker,
    ),);
  },),);
  return folders[holds.indexOf(true,)] ?? NO_ROOT;
}

//endregion Paths

export {
  folderOfWord,
  NO_ROOT,
  rootHolding,
};
