/**
 Where one row of the plan's data puts a file: the path inside its crate, and the crate it stands in.

 `the-crate-split-rounds-left-placements.ts` is this module's public surface and re-exports `crateOfRow`, `lastNameOf` and
 `targetPathOf` from here.

 The path is the whole one the plan's own step 7 writes
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order"), and the crate is the program for every row the plan
 folds into it and the library itself for a library the split lifts. A reading that prints one file's place prints the
 file's last name rather than a path of the machine it ran on.

 Unapproved and non-final: the owner declares completion.
 */
import {
  basename,
} from 'node:path';

import type {
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';
import {
  PROGRAM_CRATE,
} from './the-crate-split-rounds-left-reading.ts';
import type {
  TargetPath,
} from './the-crate-split-rounds-left-placements.ts';

//region Where a row puts a file

/**
 Where one file's placement puts it: the folder path inside its crate, and the file name the move gives it.

 The path is the whole one the plan's own step 7 writes
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order"): `<group>/<folder>/<file>.rs` under the owner's one
 level of groups for a program folder that has a group, `<folder>/<file>.rs` for a program folder the data puts directly
 under `src`, and, for a folder of a library the split lifts, the folder's own name inside the library's spelled folder. A
 row that names no file name keeps the tree's own, so its target ends at the folder.

 @param row - where the plan puts the file

 @param stands - where each target folder of the plan's data stands after the move

 @returns the folder's path inside the crate and the file name the move gives it, or the folder's key when the file that
 names each target folder's shelf holds no row for it

 @example
 ```ts
 const target = targetPathOf({ row: { crate: 'cli', folder: 'reading_the_command', file: 'one_module' }, stands });
 ```
 */
export function targetPathOf({
  row,
  stands,
}: {
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
},): TargetPath {
  /**
   Where the row's target folder stands inside its crate.
   */
  const standing = stands.standingOf(row,);
  return {
    folder: standing.folder,
    file: row.file === '' ? '' : `${row.file}.rs`,
    ...(standing.missing === undefined ? {} : { missing: standing.missing, }),
  };
}

/**
 The crate a row's file stands in after the move: the program for the program's own rows and for a library whose files fold
 into it, and the library itself for a library the split lifts.

 @param row - where the plan puts the file

 @param folded - the crate names the plan folds into the program

 @returns the crate the file stands in, named as the rows of the plan's data name it

 @example
 ```ts
 const crate = crateOfRow({ row: { crate: 'safe-file-saving', folder: 'saving_a_file', file: 'saving_a_file' }, folded: new Set(['safe-file-saving']) });
 ```
 */
export function crateOfRow({
  row,
  folded,
}: {
  readonly row: PlacementRow;
  readonly folded: ReadonlySet<string>;
},): string {
  if ((row.crate === PROGRAM_CRATE) || folded.has(row.crate,))
    return PROGRAM_CRATE;
  return row.crate;
}

/**
 The last name of a path, which a reading prints instead of the path itself.

 @param path - the path to name

 @returns its last segment

 @example
 ```ts
 const name = lastNameOf('/repo/package/git-policy/cli/src/native/lock/mod.rs');
 ```
 */
export function lastNameOf(path: string,): string {
  return basename(path,);
}

//endregion
