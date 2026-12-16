/**
 The crate root's own text after a move: its declarations given to the shelf its folders landed under, or, when the move
 leaves the folder standing, the modules the target folders declare.

 @module
 */

import { pathKindOf, } from './native-gate-paths.ts';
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
export async function theCrateRootsTextOf({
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
  readonly leavingFiles?: TheFilesLeaving;
},): Promise<string> {
  if (theFolderGoes) {
    return crateRootText({
      text,
      oldFolder,
      placements,
      group,
    },);
  }
  /**
   Each placement whose folder the move leaves with no file of its own there.
   */
  const leaving = await Promise.all(placements.map(async function leavesOne(placement) {
    if (leavingFiles === undefined) return false;
    if (!leavingFiles.sources
      .includes(placement.source,)) return false;
    /**
     What stands at the folder the placement's target lands in.
     */
    const kind = await pathKindOf({ path: join(
      crateRoot,
      'src',
      dirname(placement.target,),
    ), },);
    return kind !== 'folder';
  },),);
  return crateRootDeclaring({
    text,
    placements: placements.filter(function leaves(
      _placement,
      position
    ): boolean {
      return leaving[position] === true;
    },),
    group,
  },);
}
