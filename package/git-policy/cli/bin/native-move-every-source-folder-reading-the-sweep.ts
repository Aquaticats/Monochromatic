/**
 What one every-folder run reads before its first folder moves: the crate's own layout, the placement data, the group
 file, the rows under `layout-placement/decided/`, and the order those readings put the folders in.

 The order is the plan's own (`doc/planning/cli-git-source-layout-target-tree.md`, section "Move order", step 7: "one
 commit per source folder of the rescan's list, bottom first"). A folder's `uses/` links name the folders its code uses
 (`AGENTS.md`, rule `LYD`), so a folder comes after every folder it uses and before the folders that use it: the bottom
 of the tree moves first.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  dirname,
  join,
} from 'node:path';

import {
  type PlacementRow,
  readEveryDecidedRow,
  readPlacementData,
} from './native-source-folder-placement.ts';
import {
  type SourceLayout,
  readLayout,
} from './native-source-folder-move.ts';
import type {
  TheWordsThisCommandReads,
} from './native-move-every-source-folder-the-words-a-run-reads.ts';
import {
  groupRecordOrNothing,
  namedFolders,
} from './native-move-every-source-folder-the-folders-the-data-places.ts';
import {
  foldersHoldingPlacedRust,
  foldersStanding,
  resolvedSourceFolders,
} from './native-move-every-source-folder-the-folders-standing-under-the-source-root.ts';
import {
  foldersNamed,
  foldersPlaced,
  unnamedFolders,
} from './native-move-every-source-folder-the-folders-a-sweep-visits.ts';
import {
  folderUses,
  foldersBottomFirst,
} from './native-move-every-source-folder-the-order-the-sweep-takes.ts';

/**
 What one every-folder run reads before its first folder moves.
 */
export type TheSweepOfOneRun = {
  /**
   The crate's own layout, which names the source root and the program crate.
   */
  readonly layout: SourceLayout;
  /**
   The folders the order visits, each after every folder it uses.
   */
  readonly ordered: readonly string[];
  /**
   The folders standing under the source root that the order never names.
   */
  readonly unnamed: readonly string[];
  /**
   The data's own folder keys this tree holds no folder for.
   */
  readonly missingDataKeys: readonly string[];
};

/**
 Reads everything the sweep needs before its first folder moves.

 @param options - the words this run was given, each naming a file the readings take

 @returns the layout, the order, the folders the order never names and the keys this tree holds no folder for

 @throws PlacementDataError when a decided row or the data is not the shape a move reads

 @throws TheGroupOfEachTargetFolderError when the group file stands and is not the shape a move reads

 @example
 ```ts
 const sweep = await readTheSweep({ options });
 ```
 */
export async function readTheSweep({ options, }: {
  readonly options: TheWordsThisCommandReads;
},): Promise<TheSweepOfOneRun> {
  /**
   What the crate's own manifest and the placement data say about the tree this run moves.
   */
  const layout: SourceLayout = await readLayout({
    crateRoot: options['crate-root'],
    dataPath: options.data,
    ...(options.lifts === undefined ? {} : { liftsPath: options.lifts, }),
  },);
  /**
   The placement data's rows.
   */
  const data = await readPlacementData({ path: options.data, },);
  /**
   The group file this run reads, which a run may name and the crate's own record answers otherwise.
   */
  const groupPath: string = options.group ?? join(
    options['crate-root'],
    'layout-placement',
    'the-group-of-each-target-folder.json',
  );
  /**
   The group file's record, which names the shelf each target folder stands under.
   */
  const group = await groupRecordOrNothing({ path: groupPath, },);
  /**
   The rows under `layout-placement/decided/`, which place a file the data's rows and rules leave unplaced, and whose
   target folders stand after the move like any other.
   */
  const decided: ReadonlyMap<string, PlacementRow> = await readEveryDecidedRow({ path: options.decided, },);
  /**
   Every folder a move may put a file in: each target the data names, each shelf, each library's own folder, and each
   target a decided row names.
   */
  const named: readonly string[] = namedFolders({
    data,
    ...(group.kind === 'read' ? { group: group.group, } : {}),
    sourceRoot: layout.sourceFolder,
    decided,
  },);
  if (group.kind === 'none') {
    console.error(`native-move-every-source-folder: no group file stands at '${groupPath}', so this walk names each target as a folder of the source root and no shelf`,);
  }
  /**
   The folders standing under the source root, which a data key is resolved against.
   */
  const standing: readonly string[] = await foldersStanding({
    crateRoot: options['crate-root'],
    sourceRoot: layout.sourceFolder,
  },);
  /**
   The data's own folder keys, each as the folder it names stands in this tree: a key is a path under `src/` of the
   tree the data was written for, and a move that took the source root's own level left the folder one level up.
   */
  const resolved = resolvedSourceFolders({
    keys: [...data.folderPlacement
      .keys(),],
    standing,
  },);
  /**
   The folders those rows place a file of, each as the folder it names stands in this tree: a folder whose files only a
   decided row places is placed as surely as one the data's own table names, so the order visits it too. A folder that
   is itself a target folder is no source folder, and `foldersPlaced` leaves it out.
   */
  const decidedFolders: readonly string[] = resolvedSourceFolders({
    keys: [...new Set([...decided.keys(),].map(function folderOf(key): string {
      return dirname(key,);
    },),),],
    standing,
  },)
    .folders;
  /**
   The folders the data places, in the order the plan's "Move order" gives: every folder of the source root that holds
   Rust files, and every folder the data's folder table names.
   */
  const queued: readonly string[] = foldersPlaced({
    folders: resolved.folders,
    sourceFolders: [
      ...await foldersHoldingPlacedRust({
        crateRoot: options['crate-root'],
        sourceRoot: layout.sourceFolder,
        placements: data.placements,
      },),
      ...decidedFolders,
    ],
    targetFolders: named,
  },);
  /**
   The folders in the order the plan gives, each after the folders it uses.
   */
  const ordered: readonly string[] = foldersBottomFirst({
    folders: queued,
    uses: await folderUses({
      crateRoot: options['crate-root'],
      sourceRoot: layout.sourceFolder,
      folders: queued,
    },),
  },);
  /**
   Every folder standing under the source root that the order does not name: a move visits none of them, and a sweep
   that said "nothing left" while one stood would hide folders nothing placed.
   */
  const unnamed: readonly string[] = unnamedFolders({
    standing,
    named: foldersNamed({
      queued,
      targets: named,
      rows: [],
    },),
  },);
  return {
    layout,
    ordered,
    unnamed,
    missingDataKeys: resolved.missing,
  };
}
