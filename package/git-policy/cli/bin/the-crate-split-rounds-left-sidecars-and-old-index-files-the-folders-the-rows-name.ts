/**
 The folders the plan's rows and source folders name as targets, as paths under the crate's `src` folder.

 `the-crate-split-rounds-left-sidecars-and-old-index-files.ts` is this module's public surface and re-exports
 `targetFoldersOf` from here.

 A `mod.rs` standing in one of these folders is an index the move wrote there, and no index a source folder left behind,
 because the folder is where a row sends files and not a source folder the move has emptied. A shelf is exactly the parent
 of a group's folder, and a `mod.rs` standing in one is an index the move wrote as well, so the shelf is held beside the
 folder it holds.

 Unapproved and non-final: the owner declares completion.
 */
import type {
  PlacementData,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  targetFolderUnderSource,
} from './the-crate-split-rounds-left-placement-rules-the-folder-a-row-names.ts';

/**
 Every target folder the data's rows name, as the path each stands at under the crate's `src` folder.

 A `mod.rs` standing in one of these folders is an index the move wrote there, and no index a source folder left behind,
 because the folder is where a row sends files and not a source folder the move has emptied.

 @param data - the plan's placement data

 @param stands - where each target folder stands after the move

 @returns each target folder's path under `src`, and no path for a target the file that names each shelf holds no row for

 @example
 ```ts
 const folders = targetFoldersOf({ data, stands });
 ```
 */
export function targetFoldersOf({
  data,
  stands,
}: {
  readonly data: PlacementData;
  readonly stands: WhereEachTargetFolderStands;
},): ReadonlySet<string> {
  /**
   The folders found, by their paths under the crate's `src` folder.
   */
  const found = new Set<string>();
  for (const row of [
    ...data.placements
      .values(),
    ...data.decided
      .values(),
  ]) {
    if (row.folder === '') continue;
    holdTarget({
      found,
      path: targetFolderUnderSourceOf({
        crate: row.crate,
        folder: row.folder,
        stands,
      },),
    },);
  }
  for (const targets of data.folderTargets
    .values()) {
    for (const target of targets) {
      /**
       Where the crate and the folder of one `crate/folder` target meet.
       */
      const slash = target.indexOf('/',);
      if (slash <= 0) continue;
      holdTarget({
        found,
        path: targetFolderUnderSourceOf({
          crate: target.slice(
            0,
            slash,
          ),
          folder: target.slice(slash + 1,),
          stands,
        },),
      },);
    }
  }
  return found;
}

/**
 One target folder's path, and the shelf above it when it has one, added to the folders the reading calls targets.

 A shelf is exactly the parent of a group's folder, and a `mod.rs` standing in one is an index the move wrote, so the
 shelf is held beside the folder it holds.

 @param found - the folders found so far

 @param path - the path a target folder stands at
 */
function holdTarget({
  found,
  path,
}: {
  readonly found: Set<string>;
  readonly path: string;
},): void {
  if (path === '') return;
  found.add(path,);
  /**
   The shelf above the folder, when the folder stands under one.
   */
  const above: string = path.slice(
    0,
    Math.max(
      0,
      path.lastIndexOf('/',),
    ),
  );
  if ((above !== '') && (above !== path)) found.add(above,);
}

/**
 The folder one `crate/folder` target stands in, as a path under the crate's `src` folder.

 @param crate - the crate the target names first

 @param folder - the folder the target names second

 @param stands - where each target folder stands after the move

 @returns the folder's path under `src`, and the empty text when the file that names its shelf holds no row for it
 */
function targetFolderUnderSourceOf({
  crate,
  folder,
  stands,
}: {
  readonly crate: string;
  readonly folder: string;
  readonly stands: WhereEachTargetFolderStands;
},): string {
  /**
   The folder the row of one `crate/folder` target stands at, and no path when its shelf holds no row for it.
   */
  const { path, } = targetFolderUnderSource({
    row: {
      crate,
      folder,
      file: '',
    },
    stands,
  },);
  return path ?? '';
}
