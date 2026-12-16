/**
 The `crate/folder` targets the files an index holds land in, read from the planning data's rows and the decided rows.

 An index holds the files standing beside it and the files below a folder one of its own `mod` lines declares, and never a
 file of a nested folder that no line declares. Each target a file's row names is read once, in code unit order, and those
 targets are what says whether the index stands whole in one folder or owes one index to each of several.

 @module
 */

import { dirname, } from 'node:path';

import { parseOldIndex, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { levelDataOf, } from './native-source-folder-placement-reading-where-a-file-stands.ts';
import type {
  PlacementRow,
  PlacementData,
  SourceFile,
} from './native-source-folder-placement.ts';
import {
  keyOfStandingPath,
  levelOfDataPaths,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';

/**
 Every `crate/folder` the own rows of a folder's files name, which an index's target is read from.

 Only a file the folder's index holds is read: a `mod` line declares a file beside the index or a folder below it, and
 never a file of another folder the walk also read. A nested folder no `mod` line of the index declares is no part of the
 folder: its rows place that folder's own index, and the index of the folder above it declares none of its files. A folder
 a `mod` line declares is part of it, because that line must stand where the folder's own files land.

 @param data - the planning data

 @param files - the files of the walk that reached the folder

 @param folder - the folder the index stands in

 @param declaredFolders - the names the index's own `mod` lines declare

 @returns each target folder once, in code unit order

 @example
 ```ts
 rowTargetsOf({ data, files, folder: 'lock', declaredFolders }); // ['cli/the_notes']
 ```
 */
export function rowTargetsOf({
  data,
  files,
  folder,
  declaredFolders,
}: {
  readonly data: PlacementData;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly declaredFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   Each row's target, written the way the data writes it.
   */
  const targets = new Set<string>();
  for (const file of files) {
    if (!theFolderHoldsTheFile({
      path: file.path,
      folder,
      declaredFolders,
    },)) continue;
    /**
     The planning data's row for this file's module, and nothing when the data holds none.
     */
    const row = data.placements
      .get(file.module,);
    if (row === undefined) continue;
    targets.add(row.folder === '' ? row.crate : `${row.crate}/${row.folder}`,);
  }
  return [...targets,].toSorted();
}

/**
 Whether an index of a folder holds one file: a file standing beside the index, or a file below a folder the index's own
 `mod` lines declare.

 A folder no `mod` line of the index declares is no part of the folder the index holds, so its files place neither this
 index nor the target folder this index is read from (`layout-placement/README.md`: an index carries the lines of the
 modules its own folder holds, and a nested folder's index carries the lines of its own).

 @param path - the file's path under `src/`

 @param folder - the folder the index stands in

 @param declaredFolders - the names the index's own `mod` lines declare

 @returns whether the folder's index holds the file

 @example
 ```ts
 theFolderHoldsTheFile({ path: 'lock/read.rs', folder: 'lock', declaredFolders }); // true
 ```
 */
function theFolderHoldsTheFile({
  path,
  folder,
  declaredFolders,
}: {
  readonly path: string;
  readonly folder: string;
  readonly declaredFolders: ReadonlySet<string>;
},): boolean {
  /**
   The folder the file's path names, which is `.` for a file at the source root's own level.
   */
  const named: string = dirname(path,);
  /**
   The folder the file stands in, which is the folder the walk named for a file at the source root's own level.
   */
  const standing: string = named === '.' ? folder : named;
  if (standing === folder) return true;
  /**
   The start every path below the folder the index stands in carries.
   */
  const prefix: string = folder === '' ? '' : `${folder}/`;
  if (!standing.startsWith(prefix,)) return false;
  /**
   The file's folder below the folder the index stands in, whose first segment is the name a `mod` line declares.
   */
  const below: string = standing.slice(prefix.length,);
  if (below === '') return false;
  /**
   The first segment of the file's folder below the index's folder, which is the name a `mod` line declares.
   */
  const declared: string = below.slice(
    0,
    below.includes('/',) ? below.indexOf('/',) : below.length,
  );
  return declaredFolders.has(declared,);
}

/**
 The names one index declares with its `mod` lines, which are the files and the folders its own folder holds.

 @param text - the index's whole text

 @returns each declared name once

 @example
 ```ts
 declaredNamesOf({ text }); // ['lock_holder', 'the_lock']
 ```
 */
export function declaredNamesOf({
  text,
}: {
  readonly text: string;
},): ReadonlySet<string> {
  /**
   Each name a `mod` line of the index declares, once.
   */
  const names: Set<string> = new Set<string>();
  /**
   The index read into its carried items, of which only the `mod` lines name a file or a folder.
   */
  const parsed = parseOldIndex({ text, },);
  for (const item of parsed.items) {
    if (item.kind !== 'mod') continue;
    names.add(item.name,);
  }
  return names;
}

/**
 Every `crate/folder` the rows under `layout-placement/decided/` name for a folder's files, which an index's target is read
 from when the planning data's rows name none.

 A decided row is keyed by the path the file came from, which spells the level the data's paths carry (`native/`): a file
 standing one level up is the row the key with the level in front of its path names. A row naming the crate's own root
 rather than a folder is written as the crate alone, as `rowTargetsOf` writes it.

 @param data - the data, whose path keys give the level a decided row is looked up by

 @param decided - every decided row, keyed by the path its round wrote

 @param files - the files of the walk that reached the folder

 @param folder - the folder the index stands in, whose own files alone are read

 @param declaredFolders - the names the folder's own index declares with its `mod` lines

 @returns each target folder once, in code unit order

 @example
 ```ts
 decidedTargetsOf({ data, decided, files, folder: 'lock', declaredFolders }); // ['cli/the_notes']
 ```
 */
export function decidedTargetsOf({
  data,
  decided,
  files,
  folder,
  declaredFolders,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly declaredFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   The level the data's path keys carry, which a decided row is looked up by.
   */
  const level: string = levelOfDataPaths({
    data: levelDataOf({
      data,
      decided,
    },),
  },);
  /**
   Each target a decided row names, written the way the row writes it.
   */
  const targets = new Set<string>();
  for (const file of files) {
    /**
     A nested folder's rows place that folder's own index, and the index of the folder above it reads them only when a
     `mod` line of it declares that folder.
     */
    if (!theFolderHoldsTheFile({
      path: file.path,
      folder,
      declaredFolders,
    },)) continue;
    /**
     The row that places this file, read at the path it stands with and at that path with the level in front of it.
     */
    const row = decided.get(file.path,)
      ?? decided.get(keyOfStandingPath({
        pathUnderSource: file.path,
        level,
      },),);
    if (row === undefined) continue;
    targets.add(row.folder === '' ? row.crate : `${row.crate}/${row.folder}`,);
  }
  return [...targets,].toSorted();
}
