/**
 The path rewrites a line naming an item through an old index's re-exports needs, which name the folder that now carries the
 re-export in the old folder's place.

 A folder whose files leave it keeps no index of its own: each target folder that receives a module of it gets an index, and
 the names the old index re-exported are reached through that index's folder. A nested folder's index re-exports an item at
 `<outer>::<nested>::<item>`, and a rewrite keyed by the outer folder's name alone reaches no such path, so the pairs are
 read from each old index's own text and from the splits it answered.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';
import {
  reexportedItemsOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import type {
  FilePlacement,
  PlacementAnswer,
} from './native-source-folder-placement.ts';
import { textOrNothing, } from './native-source-folder-move-applying-a-move.ts';
import type {
  TheFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import { modulePathOfFolder, } from './native-source-folder-move-the-folders-a-line-names.ts';
import { reexportsOfTheFilesLeaving, } from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
import {
  NO_FILE_AT_THE_PATH,
  type PathRewrite,
} from './native-source-folder-move-types.ts';

/**
 Every rewrite a line naming an item of an old index's re-exports needs, longest old path first.

 @param crateRoot - the crate's root

 @param answer - what placing the folder's files answered

 @param placements - every placed file, with the rule that placed it

 @param leavingFiles - the files the folder keeps, and nothing when every file leaves

 @param oldFolder - the old folder's own name

 @param sourceRoot - the crate's source root under `src/`

 @returns the path pairs, longest old path first

 @example
 ```ts
 const reexports = await reexportsForTheMovedIndexes({ crateRoot, answer, placements, leavingFiles, sourceRoot });
 ```
 */
export async function reexportsForTheMovedIndexes({
  crateRoot,
  answer,
  placements,
  leavingFiles,
  oldFolder,
  sourceRoot,
}: {
  readonly crateRoot: string;
  readonly answer: PlacementAnswer;
  readonly placements: readonly FilePlacement[];
  readonly leavingFiles?: TheFilesLeaving;
  readonly oldFolder: string;
  readonly sourceRoot: string;
},): Promise<readonly PathRewrite[]> {
  /**
   The rewrites a line naming an item through the old index's re-exports needs, which names the folder that now carries the
   re-export in the old folder's place.

   The path a user writes names the folder whose own index re-exports the item, which is the index's folder and not the
   folder this move was handed: a nested folder's index re-exports an item at `<outer>::<nested>::<item>`, and a rewrite
   keyed by the outer folder's name alone reaches no such path.
   */
  const reexports: PathRewrite[] = (leavingFiles === undefined) || leavingFiles.theFolderGoes
    ? []
    : [...await reexportsOfTheFilesLeaving({
      crateRoot,
      oldFolder,
      leaving: leavingFiles,
      placements,
    },),];
  if ((leavingFiles === undefined) || leavingFiles.theFolderGoes) {
    for (const placement of placements) {
      if (!placement.target
        .endsWith('/mod.rs',)) continue;
      /**
       The old index's own text, which a file already at its target needs no rewrite of.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- each file's own text is read before the next
      const stood = await textOrNothing({ path: join(
        crateRoot,
        'src',
        placement.source,
      ), },);
      if (stood === NO_FILE_AT_THE_PATH) continue;
      /**
       The segments a user's path names the index's own folder by, before and after the move: the folder's path under the
       source root, which a `crate::` path never carries the source root's own level in.
       */
      const indexFolder: string = modulePathOfFolder({
        path: dirname(placement.source,),
        sourceRoot,
      },)
        .split('/',)
        .join('::',);
      /**
       The module the target folder is named by, which each re-export stands under.
       */
      const targetFolder: string = modulePathOfFolder({
        path: dirname(placement.target,),
        sourceRoot,
      },)
        .split('/',)
        .join('::',);
      for (const item of reexportedItemsOf({ text: stood, },)) {
        for (const reexported of item.names) {
          reexports.push({
            from: `${indexFolder}::${reexported}`,
            to: `${targetFolder}::${reexported}`,
          },);
        }
      }
      /**
       The folder's own path, which a `use` item that names several of the folder's names at once writes:
       `use crate::<folder>::{ A, B };` names no one re-exported name, so the per-name rewrites above never meet it. The
       folder is written whole, so its segments become those of the folder its index lands in.
       */
      reexports.push(
        {
          from: `crate::${indexFolder}::`,
          to: `crate::${targetFolder}::`,
        },
        {
          from: `${indexFolder}::`,
          to: `${targetFolder}::`,
        },
      );

    }
    for (const split of answer.splitIndexes) {
      /**
       The segments a user's path names the index's own folder by, which its file path under the source root gives.
       */
      const indexFolder: string = modulePathOfFolder({
        path: dirname(split.source,),
        sourceRoot,
      },)
        .split('/',)
        .join('::',);
      for (const reexported of split.reexportedNames) {
        reexports.push({
          from: `${indexFolder}::${reexported}`,
          to: `${split.modulePath}::${reexported}`,
        },);
      }
    }

    /**
     The same rewrites, longest old path first, so a nested folder's own path is written before the folder above it.
     */
    reexports.sort(function longestFirst(
      left,
      right
    ): number {
      return right.from
        .length
        - left.from
          .length;
    },);
  }
  return reexports;
}
