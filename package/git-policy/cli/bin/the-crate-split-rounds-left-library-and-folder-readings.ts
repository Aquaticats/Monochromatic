/**
 Rounds 7 and 11 of the crate split, read out of the plan's placement data and the package folders it names: the source
 folders the move empties, and the libraries the lifts create.

 The data is a goal and never a status. It names the folders and the crates a finished split has, and no row of it says
 whether a file has moved, so a reading compares the tree with it and never reads an answer out of it.
 */
import { join, } from 'node:path';

import {
  CORE_RUST_FOLDER,
  type ReadingContext,
  type RoundReading,
  PLACEMENT_DATA,
} from './the-crate-split-rounds-left-reading.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  isDirectory,
  manifestStands,
} from './the-crate-split-rounds-left-sources.ts';
import {
  cratePlacementOf,
  libraryCratesOf,
} from './the-crate-split-rounds-left-placement-readings.ts';

/**
 Round 7, `refactor/git-policy-cli-split-group-into-folders`: step 7's move into the target folders.

 Done is no source folder of the plan's table standing under `src/native`: the move takes every file of every placed
 source folder into a target folder, so a source folder still there is a folder still to move.

 @param context - repository root the data and the folders are read from

 @returns the reading

 @throws Error when the data holds no folder placement

 @example
 ```ts
 const reading = await roundSeven({ root: '/repo' });
 ```
 */
export async function roundSeven(context: ReadingContext,): Promise<RoundReading> {
  /**
   The source folders the plan places, by the path each carries under `src`.
   */
  const folders = (await cratePlacementOf(context,)).folders
    .filter(function isNative(folder) {
      return folder.startsWith('native/',);
    },)
    .map(function underNative(folder) {
      return folder.slice('native/'.length,);
    },);
  /**
   Which of them still stand under `src/native`, asked together.
   */
  const answered = await Promise.all(folders.map(async function stands(folder) {
    return {
      folder,
      stands: await isDirectory({ path: join(
        context.root,
        'package/git-policy/cli/src/native',
        folder,
      ), },),
    };
  },),);
  /**
   The folders that still stand.
   */
  const standing = answered
    .filter(function stillThere(one: { readonly stands: boolean }) {
      return one.stands;
    },)
    .map(function named(one: { readonly folder: string }) {
      return one.folder;
    },);
  return {
    number: 7,
    round: 'split-group-into-folders',
    done: (standing.length === 0) && (folders.length > 0),
    read: {
      count: folders.length,
      noun: 'entries',
    },
    reason: folders.length === 0
      ? `${PLACEMENT_DATA} names no source folder, so nothing proves the move`
      : standing.length === 0
        ? `none of the ${String(folders.length,)} source folders the plan places stands under src/native`
        : `${String(standing.length,)} of ${String(folders.length,)} placed source folders still stand under `
          + `src/native: ${firstFew(standing,)}`,
  };
}

/**
 Round 11, `refactor/git-policy-cli-split-lift-<library>`: step 10's lifts.

 Each library the plan places files in stands when its own package folder holds a manifest. The names and the count come
 from the plan's data, so the line does not go stale as a library is added to the order.

 @param context - repository root the data and the package folders are read from

 @returns the reading, done when every library crate has a manifest under `package/<job>/core-rust`

 @example
 ```ts
 const reading = await roundEleven({ root: '/repo' });
 ```
 */
export async function roundEleven(context: ReadingContext,): Promise<RoundReading> {
  /**
   The libraries the plan names.
   */
  const libraries = await libraryCratesOf(context,);
  /**
   Which libraries hold a manifest of their own, asked together.
   */
  const answered = await Promise.all(libraries.map(async function stands(library) {
    return {
      library,
      stands: await manifestStands({ path: libraryManifestOf({
        root: context.root,
        library,
      },), },),
    };
  },),);
  /**
   Those that hold no manifest of their own.
   */
  const absent = answered
    .filter(function missing(one: { readonly stands: boolean }) {
      return !one.stands;
    },)
    .map(function named(one: { readonly library: string }) {
      return one.library;
    },);
  return {
    number: 11,
    round: 'split-lift-<library>',
    done: (absent.length === 0) && (libraries.length > 0),
    read: {
      count: libraries.length,
      noun: 'entries',
    },
    reason: libraries.length === 0
      ? `${PLACEMENT_DATA} names no library crate, so nothing proves a lift`
      : absent.length === 0
        ? `each of the ${String(libraries.length,)} libraries the plan names holds a manifest of its own`
        : `${String(absent.length,)} of ${String(libraries.length,)} libraries hold no manifest: ${absent.join(', ',)}`,
  };
}

/**
 The manifest of one library the plan names.

 @param root - repository root the package folders are read from

 @param library - the library's job name, which the plan gives its package folder

 @returns absolute path of the manifest the library would publish itself with

 @example
 ```ts
 const manifest = libraryManifestOf({ root: '/repo', library: 'safe-file-saving' });
 ```
 */
export function libraryManifestOf({
  root,
  library,
}: {
  readonly root: string;
  readonly library: string;
},): string {
  return join(
    root,
    'package',
    library,
    CORE_RUST_FOLDER,
    'Cargo.toml',
  );
}

/**
 A path of the tree as a reading's reason names it, which every reading of this file answers with.

 @param root - repository root the path sits under

 @param path - absolute path to name

 @returns the path a reader opens from the repository's top level

 @example
 ```ts
 const named = namedInTree({ root: '/repo', path: '/repo/package/git-policy/cli/Cargo.toml' });
 ```
 */
export function namedInTree({
  root,
  path,
}: {
  readonly root: string;
  readonly path: string;
},): string {
  return nameInTree({
    root,
    path,
  },);
}
