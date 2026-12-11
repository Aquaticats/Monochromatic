/**
 The crate root's own text after a move: its declarations given to the shelf its folders landed under, or, when the move
 leaves the folder standing, the modules the target folders declare.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import type {
  TheFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';
import {
  crateRootDeclaring,
  crateRootText,
} from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';

/**
 The crate root's text after a move.

 @param text - the crate root's own text

 @param crateRoot - the crate's root, whose files the move reads

 @param oldFolder - the old folder's name

 @param placements - the placements the move writes

 @param group - the group record each target folder belongs to

 @param theFolderGoes - whether the move carries the folder away

 @param leavingFiles - the files a move of some files leaves standing, and nothing when the move carries the folder away

 @returns the text the crate root is written with

 @example
 ```ts
 const text = theCrateRootsTextOf({ text, crateRoot, oldFolder, placements, group, theFolderGoes, leavingFiles });
 ```
 */
export function theCrateRootsTextOf({
  text,
  crateRoot,
  oldFolder,
  placements,
  group,
  theFolderGoes,
  leavingFiles,
}: {
  readonly text: string;
  readonly crateRoot: string;
  readonly oldFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly theFolderGoes: boolean;
  readonly leavingFiles: TheFilesLeaving | undefined;
},): string {
  if (theFolderGoes) {
    return crateRootText({
      text,
      oldFolder,
      placements,
      group,
    },);
  }
  return crateRootDeclaring({
    text,
    placements: placements.filter(function leaves(placement): boolean {
      if (leavingFiles === undefined) return false;
      return leavingFiles.sources
        .includes(placement.source,)
        && (!existsSync(join(
          crateRoot,
          'src',
          dirname(placement.target,),
        ),));
    },),
    group,
  },);
}
