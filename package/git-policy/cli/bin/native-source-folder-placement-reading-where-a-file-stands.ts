/**
 The folder one file stands in with the targets the data gives that folder, and the decided row that places the file.

 A walk is handed a folder and reads every file under it, so a file of a nested folder stands in a folder the walk was not
 handed and takes that folder's own targets. A decided row is keyed by the path the file came from, which spells one level
 more than the tree does once the source root's own level has gone, so the reading looks for the row at the file's own path
 and at that path with the level in front of it.

 @module
 */

import { dirname, } from 'node:path';

import {
  targetFolderPath,
  wholePathOfRow,
  type WholePath,
} from './native-source-folder-placement-the-path-a-placed-file-takes.ts';
import type {
  PlacementRow,
  FolderTarget,
  TheFolderAFileStandsIn,
  PlacementData,
  SourceFile,
} from './native-source-folder-placement.ts';
import {
  keyOfStandingPath,
  levelOfDataPaths,
  standingTwiceUnder,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The sentinel of a file that no decided row places.
 */
export const NO_DECIDED_ROW: unique symbol = Symbol('a decided line names no such standing path');

/**
 The decided row that places one file, read from both of its ends.

 A decided row is keyed by the path the file came from, so a file a move already placed stands nowhere its own row's key
 names: reading the target the row gives too is what tells a second run that the file is where its row sends it. A key
 match is read first, and the target is read only when no key matches.

 @param file - the file whose row is read

 @param decided - every row under `layout-placement/decided/`

 @param data - the planning data

 @param group - the group file, absent when the caller reads no path

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @returns the row that places the file, or {@link NO_DECIDED_ROW} when no row does

 @example
 ```ts
 const row = decidedRowOf({ file, decided, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
export function decidedRowOf({
  file,
  decided,
  data,
  group,
  programCrate,
  sourceFolder,
}: {
  readonly file: SourceFile;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly data: PlacementData;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): {
  readonly row: PlacementRow;
  readonly byKey: boolean
} | typeof NO_DECIDED_ROW {
  /**
   The row keyed by the path the file stands at now, and nothing when no round wrote one there.
   */
  const byKey = decided.get(file.path,);
  if (byKey !== undefined) return {
    row: byKey,
    byKey: true,
  };
  /**
   The row a move that took the source root's own level left behind: its key still names the folder the file came from,
   and the file now stands one level up with that level gone. The key is spelled again with the level the data itself
   carries, and read only where the tree holds one file of the two names.
   */
  const level: string = levelOfDataPaths({
    data: levelDataOf({
      data,
      decided,
    },),
  },);
  /**
   The row's key as the tree spells it, read from the two names the tree holds.
   */
  const underTheLevel: { readonly underTheLevel?: string; } = standingTwiceUnder({
    pathUnderSource: file.path,
    level,
    paths: new Set(decided.keys(),),
  },);
  if (underTheLevel.underTheLevel !== undefined) {
    /**
     The row that key names, and nothing when the map holds none.
     */
    const row = decided.get(underTheLevel.underTheLevel,);
    if (row !== undefined) return {
      row,
      byKey: false,
    };
  }
  if (group === undefined) return NO_DECIDED_ROW;
  for (const row of decided.values()) {
    /**
     The path this row gives the file, or the refusal of a row whose target nothing names.
     */
    const whole: WholePath = wholePathOfRow({
      row,
      group,
      programCrate,
      sourceFolder,
      source: file.path,
    },);
    if ('refusal' in whole) continue;
    if (whole.path === file.path) return {
      row,
      byKey: false,
    };
  }
  return NO_DECIDED_ROW;
}

/**
 The targets the data gives one source folder, read at the path the folder stands at and at the path its round wrote.

 The command's reader asks the one index rule with this answer, so the two readings of a folder's targets are one.

 A `folder_placement` key names a path under `src/` as the data was written, which is one level above where the folder
 stands once the source root's own level has gone. So the folder's own key is read first, and a key whose path minus its
 first segment is the folder's path is read second, and only when the first answers nothing.

 @param data - the planning data

 @param folder - the folder's path under `src/`

 @returns the folder's targets, or nothing when the data gives it none

 @example
 ```ts
 sourceFolderTargetsOf({ data, folder: 'one_target_folder' }); // [{ target: 'cli/other_target', files: 1 }]
 ```
 */
export function sourceFolderTargetsOf({
  data,
  folder,
}: {
  readonly data: PlacementData;
  readonly folder: string;
},): readonly FolderTarget[] {
  /**
   The targets the data gives the folder at the path the tree spells it with.
   */
  const atItsPath = data.folderPlacement
    .get(folder,);
  if (atItsPath !== undefined) return atItsPath;
  /**
   The path the data's own keys spell this folder with, which carries the level exactly when they do.
   */
  const key: string = keyOfStandingPath({
    pathUnderSource: folder,
    level: levelOfDataPaths({ data: levelDataOf({
      data,
      decided: new Map(),
    },), },),
  },);
  return data.folderPlacement
    .get(key,)
    ?? [];
}

/**
 The folder one file of a walk immediately stands in, and the targets the data gives that folder.

 A walk is handed a folder and reads every file under it, so a file of a nested folder stands in a folder the walk was not
 handed, and its one target is that folder's: `health` places its own files into two target folders and
 `health/doctor_zfs_route` places its own into one. A file that stands directly in the folder of the walk is its own
 folder's file, and a file at the source root's own level stands in the folder the walk was given, which `dirname` answers
 `.` for.

 @param data - the placement data, whose `folder_placement` table gives each folder its targets

 @param file - the file, whose own path names the folder it stands in

 @param folder - the folder the walk was handed, which a file at the source root's own level stands in

 @returns the folder the file stands in and the targets the data gives that folder, empty when it gives it none

 @example
 ```ts
 theFolderTheFileStandsIn({ data, file: { path: 'health/doctor_zfs_route/a_check.rs' }, folder: 'health' });
 // { folder: 'health/doctor_zfs_route', targets: [{ target: 'cli/the_doctor_report_of_the_zfs_route', files: 23 }] }
 ```
 */
export function theFolderTheFileStandsIn({
  data,
  file,
  folder,
}: {
  readonly data: PlacementData;
  readonly file: SourceFile;
  readonly folder: string;
},): TheFolderAFileStandsIn {
  /**
   The folder the file's path names, which is `.` for a file that stands at the source root's own level.
   */
  const named: string = dirname(file.path,);
  /**
   The folder the file stands in, which is the walk's own folder for a file at the source root's level.
   */
  const ownFolder: string = named === '.' ? folder : named;
  return {
    folder: ownFolder,
    targets: sourceFolderTargetsOf({
      data,
      folder: ownFolder,
    },),
  };
}

/**
 The shape `levelOfDataPaths` reads: the decided rows' keys and the source folders' targets.
 */
type LevelData = {
  /**
   Each module's row.
   */
  readonly placements: ReadonlyMap<string, PlacementRow>;
  /**
   Each source folder's targets, keyed by the path the data spells.
   */
  readonly folderTargets: ReadonlyMap<string, readonly string[]>;
  /**
   The group of each target folder.
   */
  readonly groups: ReadonlyMap<string, string>;
  /**
   Each decided row, keyed by the path the data spells.
   */
  readonly decided: ReadonlyMap<string, PlacementRow>;
  /**
   The lifted libraries, in lift order.
   */
  readonly lifted: readonly string[];
  /**
   The crate names that fold into the program.
   */
  readonly folded: readonly string[];
};

/**
 The data a level reading takes, built from the maps this module reads.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @returns the two key sets `levelOfDataPaths` reads, in the shape it asks for

 @example
 ```ts
 levelDataOf({ data, decided });
 ```
 */
export function levelDataOf({
  data,
  decided,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
},): LevelData {
  return {
    placements: data.placements,
    folderTargets: new Map([...data.folderPlacement,].map(function targetsOfOneFolder([key, targets,]: readonly [
      string,
      readonly FolderTarget[],
    ],): [
      string,
      readonly string[],
    ] {
      return [
        key,
        targets.map(function oneTarget(target): string {
          return target.target;
        },),
      ];
    },),),
    groups: data.newTargetFolders,
    decided,
    lifted: [],
    folded: [],
  };
}

/**
 The sentinel of a source folder that no row places whole into the folder a file stands in.
 */
export const NO_WHOLE_SOURCE_FOLDER: unique symbol = Symbol('a source folder row sends those files elsewhere');

/**
 The source folder the data places whole into the folder a file stands in, and nothing when no row does.

 A source folder the data gives one target sends every file of it to that one folder, so the folder's own path is the
 whole of what the data says about those files. A source folder the data sends to several target folders stands for no
 one folder, and a target the group file holds no row for has no path a reading can compare, so neither names a folder
 here.

 @param data - the planning data

 @param group - the group file, absent when the caller holds none

 @param folder - the folder the file stands in

 @param sourceFolder - the source root's path under `src/`

 @returns the crate and folder of the row that places the whole source folder, or {@link NO_WHOLE_SOURCE_FOLDER} when
 no row does

 @example
 ```ts
 const whole = theWholeFolderTheFileStandsIn({ data, group, folder: 'native/target_folder', sourceFolder: 'native' });
 ```
 */
export function theWholeFolderTheFileStandsIn({
  data,
  group,
  folder,
  sourceFolder,
}: {
  readonly data: PlacementData;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly folder: string;
  readonly sourceFolder: string;
},): {
  readonly crate: string;
  readonly folder: string
} | typeof NO_WHOLE_SOURCE_FOLDER {
  if (group === undefined) return NO_WHOLE_SOURCE_FOLDER;
  for (const targets of data.folderPlacement
    .values()) {
    if (targets.length !== 1) continue;
    /**
     The one target this source folder's files stand in, written `crate/folder`.
     */
    const target = targets[0]
      ?.target;
    if (target === undefined) continue;
    /**
     Where the crate and the folder meet, which a target written `crate/folder` puts at its first slash.
     */
    const slash = target.indexOf('/',);
    if (slash <= 0) continue;
    /**
     The target row's own crate and folder.
     */
    const row: {
      readonly crate: string;
      readonly folder: string
    } = {
      crate: target.slice(
        0,
        slash,
      ),
      folder: target.slice(slash + 1,),
    };
    if (row.folder === '') continue;
    if (targetFolderPath({
      group,
      ...row,
      sourceFolder,
    },)
      .path
      === folder) return row;
  }
  return NO_WHOLE_SOURCE_FOLDER;
}
