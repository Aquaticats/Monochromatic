/**
 The files one folder leaves for its target folders, read from the placements and the rows that decide which of them go.
 */

import {
  dirname,
  join,
} from 'node:path';
import {
  type FilePlacement,
  type PlacementAnswer,
  type PlacementData,
  type PlacementRow,
  type RefusedFile,
  type SourceFile,
  placeSourceFiles,
  readEveryDecidedRow,
  readPlacementData,
  readSourceFiles,
} from './native-source-folder-placement.ts';
import type {
  SourceLayout,
} from './native-source-layout.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  readGroup,
  refuseRowsThatPlaceNothing,
  readLayout,
} from './native-source-folder-move-reading-the-placement.ts';
import {
  refuseCollisions,
  aRetiredIndexWhoseChildStillStands,
} from './native-source-folder-move-refusing-a-taken-target.ts';
import {
  type FilesLeavingAnswer,
  theSidecarsThatFollow,
  stayingPlacement,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

/**
 Places the files one folder leaves, reading every file's row where the file stands now.

 @param crateRoot - the crate's root

 @param folder - the folder's own path under `src/`

 @param files - the folder's files, each as the placement data reads them

 @param dataPath - the planning data's file

 @param decidedPath - the folder of decided rows

 @param liftsPath - the file naming the crates the split lifts and the ones that fold in

 @param groupPath - the file naming the shelf each target folder stands under
 group rows

 @returns the placements of the files that leave, and every file of the folder placed beside them

 @throws PlacementDataError when the planning data or the folder cannot be read
 
 @throws SourceFolderMoveRefusalError when a file that leaves is placed nowhere, when the folder would be emptied and its index
 split, or when two files would end at one target name

 @example
 ```ts
 const leaving = await readFilesLeaving({ crateRoot, folder: 'native/lock', files: ['native/lock/index_lock.rs'], dataPath, decidedPath });
 ```
 */
export async function readFilesLeaving({
  crateRoot,
  folder,
  files,
  dataPath,
  decidedPath,
  liftsPath,
  groupPath,
}: {
  readonly crateRoot: string;
  readonly folder: string;
  readonly files?: readonly string[];
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath?: string;
  readonly groupPath?: string;
},): Promise<FilesLeavingAnswer> {
  /**
   The crate's own source layout, read from its manifest and the libraries file.
   */
  const layout: SourceLayout = await readLayout({
    crateRoot,
    dataPath,
    ...(liftsPath === undefined ? {} : { liftsPath, }),
  },);
  return filesLeavingWith({
    crateRoot,
    folder,
    ...(files === undefined ? {} : { files, }),
    layout,
    group: await readGroup({
      crateRoot,
      ...(groupPath === undefined ? {} : { groupPath, }),
    },),
    data: await readPlacementData({ path: dataPath, },),
    decided: await readEveryDecidedRow({ path: decidedPath, },),
  },);
}

/**
 Places the files one folder leaves, from the rows a caller already read.

 A move of every file that no longer stands where its row names reads the folder once and keeps what the row of each file
 says, so a sweep reads the data file once rather than once per file.

 @param crateRoot - the crate's root

 @param folder - the folder's own path under `src/`

 @param files - the folder's files, each as the placement data reads them

 @param layout - the crate's own source layout, read from its manifest

 @param group - the shelf each target folder stands under

 @param data - the planning data, which places every file this move reads

 @param decided - every decided row of the placement records
 and decided rows

 @returns the placements of the files that leave, and every file of the folder placed beside them

 @throws PlacementDataError when the folder cannot be read
 
 @throws SourceFolderMoveRefusalError when a file that leaves is placed nowhere, when the folder would be emptied and its index
 split, or when two files would end at one target name

 @example
 ```ts
 const leaving = await filesLeavingWith({ crateRoot, folder, files: undefined, layout, group, data, decided });
 ```
 */
export async function filesLeavingWith({
  crateRoot,
  folder,
  files,
  layout,
  group,
  data,
  decided,
}: {
  readonly crateRoot: string;
  readonly folder: string;
  readonly files?: readonly string[];
  readonly layout: SourceLayout;
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
},): Promise<FilesLeavingAnswer> {
  /**
   What the folder's own reading answered: its files, the declarations it found, and the rows that place them.
   */
  const read: {
    readonly files: readonly SourceFile[];
    readonly declarations: ReadonlyMap<string, string>
  } = await readSourceFiles({
    crateRoot,
    folder,
  },);
  await refuseRowsThatPlaceNothing({
    crateRoot,
    data,
    sourceRoot: layout.sourceFolder,
  },);
  /**
   Every file of the folder as the data places it, which a file that stays keeps as the path it already stands at.
   */
  const placed: PlacementAnswer = placeSourceFiles({
    data,
    decided,
    folder,
    files: read.files,
    declarations: read.declarations,
    group,
    programCrate: layout.programCrate,
    sourceFolder: layout.sourceFolder,
  },);
  /**
   The refusal an index the move retires still owes a child folder, and the empty text when it owes none.
   */
  const standing = await aRetiredIndexWhoseChildStillStands({
    crateRoot,
    answer: placed,
  },);
  if (standing !== '') throw new SourceFolderMoveRefusalError(standing,);
  /**
   Every file of the folder whose own row sends it to another folder.

   A sweep leaves the folder's own index where it stands while the folder keeps standing: the index's own placement is the
   folder its rows name, and a folder whose index names a child folder of itself holds nothing there, which is the reading
   the every-folder sweep makes when it skips such an index.
   */
  const sentElsewhere: readonly string[] = read.files
    .filter(function byItsRow(file): boolean {
      if (file.path === `${folder}/mod.rs`) return false;
      if (dirname(file.path,) !== folder) return false;
      /**
       The placement the folder's own reading gave this file.
       */
      const own = placed.placements
        .find(function isThis(placement): boolean {
          return placement.source === file.path;
        },);
      if (own === undefined) return false;
      return own.source !== own.target;
    },)
    .map(function pathOf(file): string {
      return file.path;
    },);
  /**
   The files the move takes out of the folder: the files a caller named and the sidecars that follow them, or every file
   whose row sends it to another folder when a caller names none.
   */
  const leavingPaths: ReadonlySet<string> = new Set(files === undefined
    ? sentElsewhere
    : files.flatMap(function withItsSidecars(path): readonly string[] {
      /**
       The file whose sidecars follow it, which the folder's own reading found.
       */
      const subject = read.files
        .find(function isSubject(file): boolean {
          return file.path === path;
        },);
      if (subject === undefined) {
        throw new SourceFolderMoveRefusalError(
          `the source file '${path}' is not in this crate: '${join(
            crateRoot,
            'src',
            path,
          )}' holds nothing`,
        );
      }
      return [
        subject.path,
        ...theSidecarsThatFollow({
          files: read.files,
          subject,
        },),
      ];
    },),);
  /**
   The folder's own index, and nothing when the folder holds none.
   */
  const indexFile = read.files
    .find(function isTheIndex(file): boolean {
      return file.path === `${folder}/mod.rs`;
    },);
  /**
   Whether the folder goes: every file of it but its index leaves, so the index leaves too and carries the folder's own
   top doc into its target folder.
   */
  const theFolderGoes: boolean = (indexFile !== undefined)
    && read.files
      .every(function leavesOrIsTheIndex(file): boolean {
        return (file.path === indexFile.path) || leavingPaths.has(file.path,);
      },);
  if (theFolderGoes && (!placed.placements
    .some(function isTheIndex(placement): boolean {
      return placement.source === indexFile?.path;
    },))) {
    throw new SourceFolderMoveRefusalError(
      `every file of '${folder}' would leave it, and the folder's own index is one the data splits across target folders: a folder whose index splits is moved as a folder`,
    );
  }
  /**
   The placements the move writes: the files that leave at the row's path, and the folder's index where the folder goes.
   */
  const leaving: readonly FilePlacement[] = placed.placements
    .filter(function leaves(placement): boolean {
      if (leavingPaths.has(placement.source,)) return true;
      return theFolderGoes && (placement.source === indexFile?.path);
    },);
  /**
   Every file that leaves and every file that stays, each placed where it stands after the move.
   */
  const everyPlacement: readonly FilePlacement[] = placed.placements
    .map(function placedHere(placement): FilePlacement {
      /**
       Whether the move takes this file out of the folder.
       */
      const goes: boolean = leaving.some(function isLeaving(one): boolean {
        return one.source === placement.source;
      },);
      if (goes) return placement;
      /**
       The file the folder's own reading found, and nothing when its row places no file of it.
       */
      const file = read.files
        .find(function isThis(path): boolean {
          return path.path === placement.source;
        },);
      if (file === undefined) return placement;
      return stayingPlacement({
        file,
        sourceRoot: layout.sourceFolder,
        programCrate: layout.programCrate,
      },);
    },);
  /**
   The files the move places, refused one by one as the folder's own reading refuses them.
   */
  const refused: readonly RefusedFile[] = placed.refused
    .filter(function refusedALeavingFile(one): boolean {
      return leavingPaths.has(one.source,);
    },);
  /**
   What placing the files that leave answers, in the shape a folder's move reports.
   */
  const answer: PlacementAnswer = {
    placements: leaving,
    refused,
    targetFolders: [...new Set(leaving.map(function folderOf(placement): string {
      return placement.targetFolder;
    },),),].toSorted(),
    splitIndexes: [],
    removedIndexes: [],
    retiredIndexTopDocs: [],
    reportedTargetFolders: [],
  };
  if (refused.length === 0) {
    await refuseCollisions({
      crateRoot,
      answer,
    },);
  }
  return {
    answer,
    leaving: {
      folder,
      folderName: lastSegment({ path: folder, },),
      sources: leaving.map(function pathOf(placement): string {
        return placement.source;
      },),
      modules: leaving.map(function moduleOf(placement): string {
        return placement.module;
      },),
      theFolderGoes,
      everyPlacement,
    },
  };
}
