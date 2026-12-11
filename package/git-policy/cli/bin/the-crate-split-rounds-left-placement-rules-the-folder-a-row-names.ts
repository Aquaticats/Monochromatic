/**
 The keys a row's target folder is found by, and the path under the crate's `src` folder that folder stands at.

 A row names a folder's own name and a file's name, and never the group above the folder, so every reading that compares a
 row with a file compares the folder's own name with the last segment of the file's folder. A row's target folder stands
 at a path the project's own group file gives it, and a folder of a library the split lifts stands under the folder that
 library's crate name is spelled as.

 This file holds that arithmetic for every reading of a placement: `the-crate-split-rounds-left-placement-rules.ts`
 re-exports the two keys beside its own reading of the order a file's placement is found in, and
 `the-crate-split-rounds-left-placements.ts` and `the-crate-split-rounds-left-sidecars-and-old-index-files.ts` ask
 `targetFolderUnderSource` for the path a row's folder stands at.

 Unapproved and non-final: the owner declares completion.
 */
import type {
  PlacementData,
  PlacementRow,
  WhereEachTargetFolderStands,
} from './the-crate-split-rounds-left-data-shapes.ts';

//region The keys a row's folder is found by

/**
 The own name of a folder, which a row names and which a file's path holds below the group above it.

 @param folder - the row's target folder, or the folder path a file stands in

 @returns the last segment of that path

 @example
 ```ts
 const name = folderNameOf('running_every_check_in_order/running_policies_and_settling_their_corrections');
 ```
 */
export function folderNameOf(folder: string,): string {
  return folder.split('/',)
    .at(-1,)
    ?? '';
}

/**
 The key a row's destination is found by, and the key a file's own place is looked up with.

 A row names a folder's own name and a file's name, and a file stands at `<group>/<folder>/<file>.rs` in the program or
 `<crate>/<folder>/<file>.rs` in a library, so the key is the folder's own name and the file's name and never the group
 above them.

 @param folder - the row's target folder, or the folder path a file stands in

 @param file - the row's file name, or a file's own name without the Rust ending

 @returns `<the folder's own name>/<file>`

 @example
 ```ts
 const key = standingKeyOf({ folder: 'running_policies', file: 'events_of_a_policy_pass' });
 ```
 */
export function standingKeyOf({
  folder,
  file,
}: {
  readonly folder: string;
  readonly file: string;
},): string {
  return `${folderNameOf(folder,)}/${file}`;
}

//endregion

//region Where a row's target folder stands

/**
 The folder a lifted library's files stand under, which is the name the plan spells that library's crate with.

 @param crate - the crate name a row of the plan's data names

 @param stands - where each target folder of the data stands after the move, and the crate each spelled folder names

 @returns the spelled folder, and no folder at all when the crate folds into the program

 @example
 ```ts
 const spelled = spelledFolderOf({ crate: 'safe-file-saving', stands });
 ```
 */
export function spelledFolderOf({
  crate,
  stands,
}: {
  readonly crate: string;
  readonly stands: WhereEachTargetFolderStands;
},): { readonly spelled?: string } {
  for (const [spelled, name] of stands.crateOfSpelledFolder) {
    if (name === crate) return { spelled, };
  }
  return {};
}

/**
 The folder one row's target stands in, as a path under the crate's `src` folder.

 A folder of the program stands under its shelf, a one-folder entry stands under its own name, and a lifted library's
 folder stands under the folder its crate name is spelled as, though the group file's own row gives it its own name.

 @param row - the row whose target folder is read

 @param stands - where each target folder stands after the move

 @returns the folder's path under `src`, and no path when the file that names its shelf holds no row for it

 @example
 ```ts
 const folder = targetFolderUnderSource({ row: { crate: 'cli', folder: 'reading_a_command', file: '' }, stands });
 ```
 */
export function targetFolderUnderSource({
  row,
  stands,
}: {
  readonly row: PlacementRow;
  readonly stands: WhereEachTargetFolderStands;
},): { readonly path?: string } {
  /**
   Where the row's target folder stands inside its crate.
   */
  const standing = stands.standingOf(row,);
  if (standing.missing !== undefined) return {};
  /**
   The folder the crate name is spelled as, when the split lifts that crate, and nothing for the program.
   */
  const { spelled, } = spelledFolderOf({
    crate: row.crate,
    stands,
  },);
  if (spelled === undefined) return { path: standing.folder, };
  return { path: standing.folder === '' ? spelled : `${spelled}/${standing.folder}`, };
}

/**
 The folder each source folder the data places whole puts its files in, by that folder's path under `src`.

 A source folder the data gives one target sends every file of it to that one folder, so a file standing in that folder
 is a file the move already wrote there: the folder's own path is the whole of what the data says about it. A source
 folder the data sends to several target folders stands for no one folder, and a target the file that names each shelf
 holds no row for has no path a reading can compare, so neither is held here.

 @param data - the plan's placement data, and where each of its target folders stands after the move

 @returns each whole folder's row, keyed by the folder's path under the crate's `src` folder, and no row at all when the
 file that names each shelf could not be read

 @example
 ```ts
 const folders = wholeFolderAtOf({ data });
 ```
 */
export function wholeFolderAtOf({ data, }: {
  readonly data: PlacementData;
},): ReadonlyMap<string, PlacementRow> {
  /**
   The folders found, by their paths under the crate's `src` folder.
   */
  const found = new Map<string, PlacementRow>();
  /**
   Where every target folder stands after the move, and nothing when the file that names each shelf could not be read.
   */
  const { stands, } = data;
  if (stands === undefined) return found;
  for (const targets of data.folderTargets
    .values()) {
    if (targets.length !== 1) continue;
    /**
     The one target this source folder's files stand in, written `crate/folder`.
     */
    const [target,] = targets;
    if (target === undefined) continue;
    /**
     Where the crate and the folder meet, which a target written `crate/folder` puts at its first slash.
     */
    const slash = target.indexOf('/',);
    if (slash <= 0) continue;
    /**
     The row the target names, whose file name is each file's own.
     */
    const row: PlacementRow = {
      crate: target.slice(
        0,
        slash,
      ),
      folder: target.slice(slash + 1,),
      file: '',
    };
    /**
     The folder's path under `src`, which the file that names each shelf gives it.
     */
    const { path, } = targetFolderUnderSource({
      row,
      stands,
    },);
    if ((path === undefined) || (path === '')) continue;
    if (!found.has(path,)) found.set(
      path,
      row,
    );
  }
  return found;
}

//endregion
