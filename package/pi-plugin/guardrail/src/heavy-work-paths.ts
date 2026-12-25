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
const NO_ROOT: unique symbol = Symbol('no folder above holds the marker',);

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
  for (let current = folder;;) {
    if (await files.exists(join(
      current,
      marker,
    ),))
      return current;
    /**
     Folder one level up, which is the folder itself at the top of the file system.
     */
    const above = dirname(current,);
    if (above === current)
      return NO_ROOT;
    current = above;
  }
}

//endregion Paths

export {
  folderOfWord,
  NO_ROOT,
  rootHolding,
};
