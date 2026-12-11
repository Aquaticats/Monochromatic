/**
 A line whose folder end stands inside the moved folder, and the lines that name a folder the move takes away.
 */

import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  productionTextOf,
} from './native-source-folder-move-the-files-a-move-rewrites.ts';
import {
  textNamesFolder,
  shelvesOfTheMove,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  folderAfterTheMove,
  targetsOf,
} from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  AddedAllowLine,
  AllowLineAnswer,
} from './native-source-folder-move-types.ts';

/**
 The answer of a branch that no line of the list reaches, which a caller reads as a line for another branch to rewrite.
 */
export const NOT_A_LINE_OF_THIS_BRANCH: unique symbol = Symbol(
  'branch reached no line',
);

/**
 The front every path under the crate's sources carries, which a line of the list writes and a module path does not.
 */
const SOURCE_PREFIX = 'src/';

/**
 The lines a `names-group` line becomes when the folder it names stands inside the folder the move carries away.

 A line `names-group <moved>/<nested> <group>` names a folder the move empties at its folder end, so the line is written
 for the target folders the nested folder's files land in, and only where a file that lands there names the group after the
 move: a line tolerates a finding that stands, and a target folder whose files name no group carries no line. When the
 line's group end names the moved folder too, that folder is gone with the group it stood for, so the groups the line can
 name are the shelves the move's target folders stand under.

 @param words - the line's own words

 @param oldPath - the moved folder's path as the list spells it

 @param sourceFolder - the folder the move was handed

 @param placements - the files the move places

 @param newSourceText - every source file's text after the move

 @param folderPaths - the path each target folder has after the move

 @param crateRoot - the crate's root

 @param sourceRoot - the source root the crate's sources stand below

 @param levelTake - whether the move takes the source root's level

 @returns the lines the move writes, each beyond the first with the file pair that proves it, or
 {@link NOT_A_LINE_OF_THIS_BRANCH} when no file that lands in a target folder names the group

 @example
 ```ts
 const next = namesGroupOfAFolderInsideTheMovedOne({ words, oldPath, sourceFolder: 'native/parent_folder', ... });
 ```
 */
export function namesGroupOfAFolderInsideTheMovedOne({
  words,
  oldPath,
  sourceFolder,
  placements,
  newSourceText,
  folderPaths,
  crateRoot,
  sourceRoot,
  levelTake,
}: {
  readonly words: readonly string[];
  readonly oldPath: string;
  readonly sourceFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly levelTake: boolean;
},): AllowLineAnswer | typeof NOT_A_LINE_OF_THIS_BRANCH {
  /**
   The nested folder the line's first end names, as its path under `src/`.
   */
  const named: string = wordOf({
    words,
    position: 1,
  },);
  /**
   The nested folder's own path under the source folder, which its files' paths begin with.
   */
  const inside: string = named.slice(oldPath.length + 1,);
  /**
   This move's placements of the nested folder's files, which are the ones whose new folder the line is written for.
   */
  const moved: readonly FilePlacement[] = placements.filter(function isInTheNestedFolder(placement): boolean {
    return placement.source
      .startsWith(`${sourceFolder}/${inside}/`,);
  },);
  if (moved.length === 0) return NOT_A_LINE_OF_THIS_BRANCH;
  /**
   The group the line names at its second end, and its path after the move.
   */
  const group: string = wordOf({
    words,
    position: 2,
  },);
  /**
   The group's path after the move.
   */
  const groupAfter: string = folderAfterTheMove({
    path: group,
    levelTake,
    sourceRoot,
  },);
  /**
   Whether this move carries the group folder away, which leaves only the shelves its children land under. A move of some
   of a folder's files leaves the folder standing with the files it keeps, and then the group the line names stands as it
   is.
   */
  const theGroupGoes: boolean = ((group === oldPath) || group.startsWith(`${oldPath}/`,))
    && (!placements.some(function keepsAFileThere(placement): boolean {
      return `src/${placement.target}`.startsWith(`${groupAfter}/`,);
    },));
  /**
   The groups the line can name after the move: the group it names where that folder stands, and otherwise each shelf this
   move's target folders stand under, because the group folder's own children are the folders that land there.
   */
  const groups: readonly string[] = theGroupGoes
    ? shelvesOfTheMove({
      placements,
      folderPaths,
    },)
      .map(function underSrc(shelf): string {
        return `src/${shelf}`;
      },)
    : [folderAfterTheMove({
      path: group,
      levelTake,
      sourceRoot,
    },),];
  /**
   The lines the move writes.
   */
  const lines: string[] = [];
  /**
   Each line beyond the first, with the file pair that proves it.
   */
  const added: AddedAllowLine[] = [];
  for (const target of targetsOf({ placements: moved, },)) {
    /**
     The path the target folder stands at after the move, which the line's folder end names.
     */
    const folder: string = `src/${folderPaths.get(target,) ?? target}`;
    for (const oneGroup of groups) {
      /**
       The files that land in that target folder and name the group after the move, which are the line's proof.
       */
      const proof: readonly string[] = filesNamingTheFolderAfterTheMove({
        placements: moved,
        target,
        folder: oneGroup,
        newSourceText,
        crateRoot,
        folderPaths,
        sourceRoot,
      },);
      if (proof.length === 0) continue;
      /**
       The line this pair of folders writes.
       */
      const line: string = `names-group ${folder} ${oneGroup}`;
      /**
       Whether this line takes the old line's place, whose finding is answered where it stands.
       */
      const first: boolean = lines.length === 0;
      lines.push(line,);
      if (first) continue;
      added.push({
        line,
        usedBy: proof,
        stoodBefore: proof,
      },);
    }
  }
  return {
    lines,
    added,
  };
}

/**
 The files of one target folder whose text after the move names a folder.

 @param placements - the files of the nested folder this move carries

 @param target - the target folder whose files are read

 @param folder - the folder the line names, as the list spells it

 @param newSourceText - every source file's text after the move

 @param crateRoot - the crate's root

 @param folderPaths - the path each target folder has after the move

 @param sourceRoot - the source root the crate's sources stand below

 @returns each file's path as the tree held it, in code unit order

 @example
 ```ts
 const files = filesNamingTheFolderAfterTheMove({ placements: moved, target: 'the_lock', folder: 'src/the_group', ... });
 ```
 */
function filesNamingTheFolderAfterTheMove({
  placements,
  target,
  folder,
  newSourceText,
  crateRoot,
  folderPaths,
  sourceRoot,
}: {
  readonly placements: readonly FilePlacement[];
  readonly target: string;
  readonly folder: string;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   Each file of the target folder whose text names the folder.
   */
  const files: string[] = [];
  for (const placement of placements) {
    if (placement.targetFolder !== target) continue;
    /**
     The file's path as the tree held it before the move.
     */
    const standing: string = `src/${placement.source}`;
    if (!textNamesFolder({
      text: productionTextOf({
        text: newSourceText.get(standing,) ?? '',
        path: standing,
      },),
      folder: folder.startsWith(SOURCE_PREFIX,) ? folder.slice(SOURCE_PREFIX.length,) : folder,
      sourceRoot,
      crateRoot,
      folderPaths,
    },)) continue;
    files.push(standing,);
  }
  return files.toSorted();
}
