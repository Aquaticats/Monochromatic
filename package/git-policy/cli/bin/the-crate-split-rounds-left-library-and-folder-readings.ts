/**
 Round 11 of the crate split, read out of the plan's placement data and out of the package folders it names: the libraries
 the lifts create.

 The data is a goal and never a status. It names the crates a finished split has, and no row of it says whether a crate
 stands, so the reading compares the tree with it and never reads an answer out of it.
 */
import { join, } from 'node:path';

import {
  CORE_RUST_FOLDER,
  type ReadingContext,
  type RoundReading,
  PLACEMENT_DATA,
  PROGRAM_CRATE,
} from './the-crate-split-rounds-left-reading.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { placementsIn, } from './the-crate-split-rounds-left-placements.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import { manifestStands, } from './the-crate-split-rounds-left-sources.ts';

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
   Every crate the plan names, of which the program's own is the one that is not a library.
   */
  const crates = placementsIn(await placementDataOf(context,),)
    .crates
    .filter(function isALibrary(crate) {
      return crate !== PROGRAM_CRATE;
    },);
  /**
   The libraries the plan names.
   */
  const libraries = crates;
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
