/**
 Where the mover places one file, as the row of the plan it goes by, the targets an old index is split into, or the
 sentence that refuses it.

 The rules are the mover's own, in the order `layout-placement/README.md` gives them, and the row is what the move would
 write: this is the one reading of a file's place, so the split command's reading calls it rather than carrying a copy of
 it. A sidecar is answered by the file beside this one, which is handed this reading for the subject it follows.

 @module
 */

import { join, } from 'node:path';

import {
  decidedRowOf,
  NO_DECIDED_ROW,
  theFolderTheFileStandsIn,
} from './native-source-folder-placement-reading-where-a-file-stands.ts';
import { isIndex, } from './native-source-folder-placement-the-names-of-a-file.ts';
import { rowByItsOwnModule, } from './native-source-folder-placement-the-row-of-a-files-own-module.ts';
import { theRowOfASidecar, } from './native-source-folder-placement-the-row-of-a-sidecar.ts';
import { indexTargetOf, } from './native-source-folder-placement-the-target-folders-of-an-index.ts';
import type {
  PlacementRow,
  FolderTarget,
  TheFolderAFileStandsIn,
  TheCallersOrderForASubject,
  PlacementData,
  SourceFile,
  OneFilesPlacement,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The words that say how many targets a folder has, for a refusal that names the count.

 @param folderTargets - the folder's targets, as the data gives them

 @returns the words naming the count

 @example
 ```ts
 folderTargetsSentence({ folderTargets: [] }); // 'no target'
 ```
 */
function folderTargetsSentence({ folderTargets, }: {
  readonly folderTargets: readonly FolderTarget[];
},): string {
  if (folderTargets.length === 0) return 'no target';
  return `several targets (${folderTargets.map(function named(target): string {
    return target.target;
  },)
    .join(', ')})`;
}

/**
 Where the mover places one file, as the row of the plan it goes by, or the sentence that refuses it.

 The rules are the mover's own, in the order `layout-placement/README.md` gives them, and the row is what the move would
 write: this is the one reading of a file's place, so the split command's reading calls it rather than carrying a copy of
 it. A folder's old index goes to the one target folder the data gives the folder, or is split; a sidecar follows its
 subject, then its own row, then the file that mounts it by a `#[path]` line; and a file whose own module's rules place it
 is placed by the row, the split rule, the one target of its folder and then a decided row.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the folder's path under `src/`

 @param files - the files of that folder

 @param declarations - the declaring file of every name a `#[path]` line gives, absent when the caller reads none

 @param file - the file to place

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @param chain - the sidecars a chain of subjects has followed, absent at its first step

 @param own - the folder the file stands in, absent when the caller reads it itself

 @param placeTheSubject - the caller's own order, absent when the caller handed none

 @returns the row and its rule, the targets an old index is split into, the refusal sentence, or nothing when the file's
 own module's rules decide

 @example
 ```ts
 const placed = placementRowOfOneFile({ data, decided, folder: 'lock', files, declarations, file, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
export function placementRowOfOneFile({
  data,
  decided,
  folder,
  files,
  declarations,
  file,
  group,
  programCrate,
  sourceFolder,
  chain,
  own,
  placeTheSubject,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations?: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly chain?: ReadonlySet<string>;
  readonly own?: TheFolderAFileStandsIn;
  readonly placeTheSubject?: TheCallersOrderForASubject;
},): OneFilesPlacement {
  /**
   The folder the file immediately stands in, and the targets the data gives that folder: a file of a nested folder takes
   its own folder's one target, whatever folder the walk was handed.
   */
  const standingHere = own ?? theFolderTheFileStandsIn({
    data,
    file,
    folder,
  },);
  /**
   The folder's own index, whose one target the data names, or the several it is split into.
   */
  if (isIndex({ module: file.module, },)) {
    /**
     The folder's own target, or the several target folders its index is split into.
     */
    const index = indexTargetOf({
      data,
      decided,
      files,
      folder: standingHere.folder,
      folderTargets: standingHere.targets,
      text: file.text,
    },);
    if (index.found) {
      return {
        row: {
          crate: index.crate,
          folder: index.folder,
          file: file.module,
        },
        rule: index.fromTheRow
          ? `its source folder's one target ${standingHere.folder}`
          : 'the one target folder its own rows name',
      };
    }
    if (index.rows
      .length
      > 1) return { splitsInto: index.rows, };
    return {
      refusal: `'${file.path}' is the index of a folder the data gives ${folderTargetsSentence({ folderTargets: index.everyTarget, },)}, so the tool cannot tell which target folder's index it becomes`,
    };
  }
  /**
   A test target's root, which the crate's manifest names at the path it stands at: it is no sidecar, so no subject places
   it, and the row a round of the placement data writes in `layout-placement/decided/` plans it. The `#[path]` lines of
   its own text declare the modules of its folder, which follow it as they follow any other subject.
   */
  if (file.testTarget) {
    /**
     The decided row that plans a test target's root, and nothing when no round wrote one.
     */
    const decidedRow = decidedRowOf({
      file,
      decided,
      data,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
    },);
    if (decidedRow === NO_DECIDED_ROW) {
      return {
        refusal: `'${file.path}' is the root of a test target the crate's manifest names, and it is no sidecar: no subject places it, and no row in layout-placement/decided/ plans it`,
      };
    }
    return {
      row: decidedRow.row,
      rule: 'its own decided row in layout-placement/decided/, which plans a test target\'s root',
    };
  }
  /**
   The sidecar's subject, and where the subject goes, which the sidecar takes, or the placement its own module's rules
   name when the subject has none.
   */
  if (file.sidecar) {
    return theRowOfASidecar({
      data,
      decided,
      folder,
      files,
      declarations: declarations ?? new Map(),
      file,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
      own: standingHere,
      ...(chain === undefined ? {} : { chain, }),
      ...(placeTheSubject === undefined ? {} : { placeTheSubject, }),
      placeTheFile: function placeTheSubjectFile({
        file: subjectFile,
        own: subjectOwn,
        chain: subjectChain,
      },): OneFilesPlacement {
        return placementRowOfOneFile({
          data,
          decided,
          folder,
          files,
          declarations: declarations ?? new Map(),
          file: subjectFile,
          ...(group === undefined ? {} : { group, }),
          programCrate,
          sourceFolder,
          ...(subjectOwn === undefined ? {} : { own: subjectOwn, }),
          ...(subjectChain === undefined ? {} : { chain: subjectChain, }),
        },);
      },
    },);
  }
  return rowByItsOwnModule({
    data,
    decided,
    folder,
    files,
    file,
    ...(group === undefined ? {} : { group, }),
    programCrate,
    sourceFolder,
    own: standingHere,
  },);
}
