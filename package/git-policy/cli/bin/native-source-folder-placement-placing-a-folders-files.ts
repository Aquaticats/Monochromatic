/**
 Every file of one source folder placed by the data and the rules, in the order the placement guide gives them.

 The order is `layout-placement/README.md`'s: a row of the data, then the rule for a module split from a placed one, then
 the one target of the folder the file stands in, then a row of `layout-placement/decided/`, with a sidecar following its
 subject and a folder's own index going whole into the folder's one target or being split into one index for each of
 several. The files are placed in two passes, because an index may stand before the files it declares and reads the
 placement of each.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';

import { theTopDocWithoutTheList, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { placementRowOfOneFile, } from './native-source-folder-placement-one-files-placement.ts';
import { theFolderTheFileStandsIn, } from './native-source-folder-placement-reading-where-a-file-stands.ts';
import { placeIndexFile, } from './native-source-folder-placement-splitting-a-folders-index.ts';
import { isIndex, } from './native-source-folder-placement-the-names-of-a-file.ts';
import { targetOf, } from './native-source-folder-placement-the-path-a-placed-file-takes.ts';
import { placeByItsOwnModule, } from './native-source-folder-placement-the-row-of-a-files-own-module.ts';
import type {
  PlacementRow,
  PlacementData,
  SourceFile,
  FilePlacement,
  RefusedFile,
  SplitIndexPlacement,
  RetiredIndexTopDoc,
  PlacementAnswer,
  OneFilesPlacement,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 Places every file of one source folder by the data and the rules, in the order the README gives them.

 The order is the one `layout-placement/README.md` writes: a row of the data, then the rule for a module split from a
 placed one (the longest module name the file begins, on an underscore boundary), then the one target of the folder the
 file stands in, then a row of `layout-placement/decided/`. A sidecar follows its subject, found from its `#[path]` line or
 from its name, and a folder's own index goes to the folder's one target, or is split into one index for each target folder
 its declared modules go to.

 The folder's files are placed in two passes, because an index may stand before the files it declares and reads the
 placement of each: the first places every file but the index, and the second answers each file in the walk's order.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the folder's path under `src/`

 @param files - the files of that folder

 @param declarations - the declaring file of every name a `#[path]` line gives

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @returns each placed file with its target path and its rule, each file nothing places with its refusal, and each index
 the folder's own index was split into

 @example
 ```ts
 const answer = placeSourceFiles({ data, decided, folder: 'lock', files, declarations, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
export function placeSourceFiles({
  data,
  decided,
  folder,
  files,
  declarations,
  group,
  programCrate,
  sourceFolder,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): PlacementAnswer {
  /**
   The placement of each file but the folder's own index, keyed by the file's path under `src/`, or the sentence that
   refuses it.
   */
  const placed: ReadonlyMap<string, FilePlacement | string> = new Map(files
    .filter(function isNoIndex(file): boolean {
      return !isIndex({ module: file.module, },);
    },)
    .map(function placedOne(file): [
      string,
      FilePlacement | string
    ] {
      return [
        file.path,
        placeOne({
          data,
          decided,
          folder,
          files,
          declarations,
          file,
          group,
          programCrate,
          sourceFolder,
        },),
      ];
    },),);
  /**
   Every file of the folder but its index that a row or a rule places, which the index reads the placement of each
   declared module from.
   */
  const placedFiles: readonly FilePlacement[] = [...placed.values(),].filter(function isPlaced(one): one is FilePlacement {
    return (typeof one) !== 'string';
  },);
  /**
   Each placed file, and each file nothing places.
   */
  const placements: FilePlacement[] = [];
  /**
   Each file of the folder that nothing places, with the sentence that says what is wrong with it.
   */
  const refused: RefusedFile[] = [];
  /**
   Each index the folder's own index was split into, each target folder a split reported, and each old index a split
   replaced.
   */
  const splitIndexes: SplitIndexPlacement[] = [];
  /**
   Every target folder a split reported without refusing the folder, in the module's own words.
   */
  const reportedTargetFolders: string[] = [];
  /**
   Every old index a split replaced, which the move removes.
   */
  const removedIndexes: string[] = [];
  /**
   Each old index this move retires without carrying a line of it into any target folder, with its own path.
   */
  const retiredIndexTopDocs: RetiredIndexTopDoc[] = [];
  for (const file of files) {
    if (!isIndex({ module: file.module, },)) {
      /**
       The one placement this file was given before the walk, or the sentence that refused it.
       */
      const one = placed.get(file.path,);
      if (one === undefined) continue;
      if ((typeof one) === 'string') {
        refused.push({
          source: file.path,
          message: one,
        },);
        continue;
      }
      placements.push(one,);
      continue;
    }
    /**
     Where the folder's index goes: one file for the folder's one target, one index for each of several target folders,
     or the sentences that refuse it.
     */
    const answer = placeIndexFile({
      data,
      decided,
      folder,
      files,
      placements: placedFiles,
      group,
      programCrate,
      sourceFolder,
      file,
    },);
    if ('refusals' in answer) {
      for (const message of answer.refusals) {
        refused.push({
          source: file.path,
          message,
        },);
      }
      continue;
    }
    if ('retired' in answer) {
      removedIndexes.push(file.path,);
      retiredIndexTopDocs.push({
        source: file.path,
        folder: dirname(file.path,),
        children: answer.children,
        topDoc: theTopDocWithoutTheList({ text: file.text, },),
      },);
      continue;
    }
    if ('placement' in answer) {
      placements.push(answer.placement,);
      continue;
    }
    splitIndexes.push(...answer.indexes,);
    reportedTargetFolders.push(...answer.reported,);
    removedIndexes.push(file.path,);
  }
  return {
    placements,
    refused,
    splitIndexes,
    removedIndexes,
    retiredIndexTopDocs,
    reportedTargetFolders,
    targetFolders: targetFoldersOf({ placements, },),
  };
}

/**
 The target folders one folder's placed files go to, each once, in code unit order.

 A folder whose index is split holds no placement for it, so the folders a split writes are the folders its placed files go
 to and no list of its own.

 @param placements - the placements of the folder's files

 @returns each target folder's name

 @example
 ```ts
 targetFoldersOf({ placements }); // ['target_one', 'target_two']
 ```
 */
function targetFoldersOf({ placements, }: {
  readonly placements: readonly FilePlacement[];
},): readonly string[] {
  return [...new Set(placements.map(function folderOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted();
}

/**
 One file's placement, or the sentence that refuses it.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the folder's path under `src/`

 @param files - the files of that folder

 @param declarations - the declaring file of every name a `#[path]` line gives

 @param file - the file to place

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @returns the file's placement, or the refusal sentence

 @example
 ```ts
 placeOne({ data, decided, folder, files, declarations, file, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
function placeOne({
  data,
  decided,
  folder,
  files,
  declarations,
  file,
  group,
  programCrate,
  sourceFolder,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): FilePlacement | string {
  /**
   The row the mover places this file by, or the several an old index is split into.
   */
  const answer: OneFilesPlacement = placementRowOfOneFile({
    data,
    decided,
    folder,
    files,
    declarations,
    file,
    group,
    programCrate,
    sourceFolder,
  },);
  /**
   The sentence a folder's index gives when the data places the folder into several target folders and the file that
   follows that index has no one of them to go with.
   */
  if ('splitsInto' in answer) {
    /**
     The target folders the old index is split into.
     */
    const into: readonly string[] = answer.splitsInto;
    return `'${file.path}' is the index of a folder the data places into ${String(into.length,)} target folders (${into.join(', ')}), so the file that follows it goes with no one of them: each target folder owes an index of its own, and the index's lines are split among them`;
  }
  if ('byItsOwnRules' in answer) {
    return placeByItsOwnModule({
      data,
      decided,
      folder,
      files,
      file,
      group,
      programCrate,
      sourceFolder,
      own: theFolderTheFileStandsIn({
        data,
        file,
        folder,
      },),
    },);
  }
  if ('refusal' in answer) return answer.refusal;
  return targetOf({
    file,
    row: answer.row,
    rule: answer.rule,
    group,
    programCrate,
    sourceFolder,
  },);
}
