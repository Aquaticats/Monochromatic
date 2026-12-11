/**
 Every target folder one folder's own index goes into, and the one folder whose index it becomes whole.

 The folder's own entry in `folder_placement` names one target, and each row of a file the index holds may name another, so
 an index owes one index to each folder the two together name. The command's reader and the move both ask this one reading,
 so the two answers cannot drift apart (`layout-placement/README.md`, the index paragraph).

 @module
 */

import { folderNamed, } from './native-source-folder-placement-reading-the-planning-data.ts';
import {
  decidedTargetsOf,
  declaredNamesOf,
  rowTargetsOf,
} from './native-source-folder-placement-the-rows-an-index-reads.ts';
import type {
  PlacementRow,
  FolderTarget,
  PlacementData,
  SourceFile,
} from './native-source-folder-placement.ts';

/**
 Every `crate/folder` one folder's own index goes into: the target the folder's own entry names, and each target a file the
 index holds has a row of its own for.

 An index holds a file standing beside it and a file below a folder one of its `mod` lines declares, so the file list a
 caller hands is the walk of the folder, which reads the folder and every folder below it. A folder whose own entry names
 one target can still send one of its files elsewhere, by that file's own row, and its index then owes one index to each of
 those targets rather than one whole index in the folder its own entry names. The command's reader and the move both ask
 this one function, so the two answers cannot drift apart (`layout-placement/README.md`, the index paragraph).

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param files - the files of the walk that reached the folder

 @param folder - the folder the index stands in

 @param text - the index's whole text

 @param folderTargets - the targets the data gives the folder

 @returns each target folder once, in code unit order

 @example
 ```ts
 const folders = indexTargetFoldersOf({ data, decided, files, folder: 'safe_file_saving', text, folderTargets });
 ```
 */
export function indexTargetFoldersOf({
  data,
  decided,
  files,
  folder,
  text,
  folderTargets,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly text: string;
  readonly folderTargets: readonly FolderTarget[];
},): readonly string[] {
  /**
   The names the index declares with its `mod` lines, which say which of the files the walk read its own folder holds.
   */
  const declaredFolders: ReadonlySet<string> = declaredNamesOf({ text, },);
  /**
   Each `crate/folder` the folder's own rows name: a row of the planning data, and a row under
   `layout-placement/decided/`, which is the only row the files of a folder the data's table leaves out have.
   */
  const rows: readonly string[] = [...new Set([
    ...rowTargetsOf({
      data,
      files,
      folder,
      declaredFolders,
    },),
    ...decidedTargetsOf({
      data,
      decided,
      files,
      folder,
      declaredFolders,
    },),
  ],),].toSorted();
  /**
   The one target the data gives the folder in its own `folder_placement` row, and nothing when it gives it none or
   several.
   */
  const fromTheRow = folderTargets.length === 1 ? folderTargets[0] : undefined;
  /**
   Every target the index's declarations and the folder's own entry name, once each.
   */
  const named: ReadonlySet<string> = new Set([
    ...fromTheRow === undefined ? [] : [fromTheRow.target],
    ...rows,
  ],);
  return [...named,].toSorted();
}

/**
 Where one folder's own index goes, and what names the folders when it goes nowhere.

 An index stands whole in one target folder only when every file its folder holds lands there: the files beside it and the
 files below a folder one of its `mod` lines declares. The folder's own entry in `folder_placement` names that folder, and
 no file the index holds has a row of its own naming another. A folder whose files land in several target folders owes one
 index to each of them, because each index carries the `mod` lines, the `use` items and the list entries of the files that
 stand beside it and of no other (`AGENTS.md` rule `LYF`). A folder the data gives several targets and whose files' rows
 name none of them has no one folder its index could become.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`, keyed by the path its round wrote

 @param files - the files of the folder the walk was handed, of which only the ones this index holds are read

 @param folder - the folder the index stands in, whose own rows alone are read

 @param folderTargets - the targets the data gives the folder, as its `folder_placement` row holds them

 @param text - the index's whole text, whose `mod` lines name the files and the folders its folder holds

 @returns the one target folder when the folder's files land in one, with the `crate/folder` rows and the data's own
 targets beside it

 @example
 ```ts
 indexTargetOf({ data, decided, files, folder, folderTargets, text });
 ```
 */
export function indexTargetOf({
  data,
  decided,
  files,
  folder,
  folderTargets,
  text,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly folderTargets: readonly FolderTarget[];
  readonly text: string;
},): IndexTargetChoice {
  /**
   The one target the data gives the folder in its own `folder_placement` row, and nothing when it gives it none or
   several.
   */
  const fromTheRow = folderTargets.length === 1 ? folderTargets[0] : undefined;
  /**
   Every `crate/folder` the files of the folder the index stands in land in, which is the one rule both readers ask.
   */
  const named: readonly string[] = indexTargetFoldersOf({
    data,
    decided,
    files,
    folder,
    text,
    folderTargets,
  },);
  /**
   The one `crate/folder` the index's own target is read from, and nothing when the folder's files land in more than one
   folder: a move splits that folder's index, and each target folder's index carries the lines its own files' modules are
   declared by.
   */
  const only = named.length === 1 ? named[0] : undefined;
  /**
   The one target folder, and the folder's own name where there is none.
   */
  const chosen = only === undefined
    ? undefined
    : folderNamed({ target: only, },);
  return {
    found: chosen !== undefined,
    crate: chosen?.crate ?? '',
    folder: chosen?.folder ?? '',
    fromTheRow: fromTheRow !== undefined,
    rows: named,
    everyTarget: folderTargets,
  };
}

/**
 Where one folder's own index goes, and what names the folders when it goes nowhere.

 `found` says whether the folder has one target folder at all, and `fromTheRow` whether the data's `folder_placement` row
gave it rather than the folder's own rows, so a refusal can say which of the two named the target.
 */
type IndexTargetChoice = {
  readonly found: boolean;
  readonly crate: string;
  readonly folder: string;
  readonly fromTheRow: boolean;
  readonly rows: readonly string[];
  readonly everyTarget: readonly FolderTarget[];
};
