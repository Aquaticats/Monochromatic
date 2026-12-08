/**
 The order `layout-placement/README.md` gives a file's placement in: a row of the planning data, then the split rule, then
 the rule of a source folder with one target, and last a row the coordinating session decided.

 One reading of that order serves every file, so no round carries a copy of it.
 */
import type {
  PlacementData,
  PlacementRow,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  folderOf,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';

/**
 The placed module one module splits from: the module of its own source folder whose name is the longest start of it that
 ends on an underscore.

 The planning data keys its rows by module name and says nothing about the source folder, so this is the rule as the names
 answer it, over every module the plan knows.

 @param data - the plan's placement data

 @param module - the module to place

 @returns the row of the module it splits from, and nothing when no placed module is such a start

 @example
 ```ts
 const from = splitFrom({ data, module: 'candidate_store_lifecycle' });
 ```
 */
function splitFrom({
  data,
  module,
}: {
  readonly data: PlacementData;
  readonly module: string;
},): { readonly row?: PlacementRow } {
  /**
   The longest placed module whose name is a start of this one ending on an underscore.
   */
  const longest = { name: '', };
  for (const placed of data.placements
    .keys()) {
    if (placed.length >= module.length)
      continue;
    if (!module.startsWith(`${placed}_`,))
      continue;
    if (placed.length
      > longest.name
        .length)
      longest.name = placed;
  }
  /**
   That module's row, when the plan places one of that name.
   */
  const chosen = longest.name === '' ? undefined : data.placements
    .get(longest.name,);
  return chosen === undefined ? {} : { row: chosen, };
}

/**
 The one target of a source folder, when every target that folder holds names one crate.

 @param data - the plan's placement data

 @param folder - the folder's path under the crate's `src` folder

 @returns the folder a file of that source folder goes to, and nothing when the folder is unknown or its targets disagree

 @example
 ```ts
 const target = oneTargetOf({ data, folder: 'native/lock' });
 ```
 */
function oneTargetOf({
  data,
  folder,
}: {
  readonly data: PlacementData;
  readonly folder: string;
},): { readonly row?: PlacementRow } {
  /**
   The targets this folder holds, each written `crate/folder`.
   */
  const targets = data.folderTargets
    .get(folder,);
  if ((targets === undefined) || (targets.length === 0))
    return {};
  /**
   The crates those targets name.
   */
  const crates = new Set<string>();
  for (const target of targets) {
    /**
     The crate a target names first, which is its crate.
     */
    const [crate,] = target.split('/',);
    if (crate !== undefined)
      crates.add(crate,);
  }
  if (crates.size !== 1)
    return {};
  /**
   The one crate every target of this folder names.
   */
  const [crate,] = [...crates,];
  /**
   The one folder those targets name, when they name one folder.
   */
  const folders = new Set<string>();
  for (const target of targets) {
    /**
     The folder a target names second, which is its target folder.
     */
    const [, into,] = target.split('/',);
    folders.add(into ?? '',);
  }
  if ((crate === undefined) || (folders.size !== 1))
    return {};
  /**
   The folder every target of this source folder names.
   */
  const [into,] = [...folders,];
  return {
    row: {
      crate,
      folder: into ?? '',
      file: '',
    },
  };
}

/**
 Read one file's placement in the order `layout-placement/README.md` gives.

 @param data - the plan's placement data

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns where the plan puts the file, and nothing when none of the four sources places it

 @example
 ```ts
 const row = placementIn({ data, pathUnderSource: 'native/lock/index_lock_evidence.rs' });
 ```
 */
export function placementIn({
  data,
  pathUnderSource,
}: {
  readonly data: PlacementData;
  readonly pathUnderSource: string;
},): { readonly row?: PlacementRow } {
  /**
   The module this file declares.
   */
  const module = moduleOf({ pathUnderSource, },);
  /**
   A row of the planning data, which is the first source the README names.
   */
  const planned = data.placements
    .get(module,);
  if (planned !== undefined)
    return { row: planned, };
  /**
   The split rule, which gives the module its own name in the target its sibling's row names.
   */
  const { row: sibling, } = splitFrom({
    data,
    module,
  },);
  if (sibling !== undefined) {
    return {
      row: {
        crate: sibling.crate,
        folder: sibling.folder,
        file: module,
      },
    };
  }
  /**
   The rule of a source folder with one target.
   */
  const { row: target, } = oneTargetOf({
    data,
    folder: folderOf({ pathUnderSource, },),
  },);
  if (target !== undefined) {
    return {
      row: {
        crate: target.crate,
        folder: target.folder,
        file: module,
      },
    };
  }
  /**
   The last source the placement README names: a row the coordinating session decided.
   */
  const decided = data.decided
    .get(pathUnderSource,);
  return decided === undefined ? {} : { row: decided, };
}
