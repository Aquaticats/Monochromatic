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
} from './native-source-folder-move-types.ts';

/**
 The lines a `names-group` line becomes when the folder it names stands inside the folder the move carries away.

 A line `names-group <moved>/<nested> <group>` names a folder the move empties at its folder end, so the line is written
 for the target folders the nested folder's files land in, and only where a file that lands there names the group after the
 move: a line tolerates a finding that stands, and a target folder whose files name no group carries no line. When the
 line's group end names the moved folder too, that folder is gone with the group it stood for, so the groups the line can
 name are the shelves the move's target folders stand under.

 @param options - the line's words, the moved folder, the source folder's path, the placement, the rewritten sources, the
 target folders' paths, the crate's root, the source root and whether the move takes that root's own level

 @returns the lines the move writes, each beyond the first with the file pair that proves it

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
},): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[]
} | undefined {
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
  if (moved.length === 0) return undefined;
  /**
   The group the line names at its second end, and its path after the move.
   */
  const group: string = wordOf({
    words,
    position: 2,
  },);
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
  const lines: string[] = [];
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
      const line: string = `names-group ${folder} ${oneGroup}`;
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

 @param options - the nested folder's placement, the target folder, the folder the line names and the rewritten sources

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
  const files: string[] = [];
  for (const placement of placements) {
    if (placement.targetFolder !== target) continue;
    const standing: string = `src/${placement.source}`;
    if (!textNamesFolder({
      text: productionTextOf({
        text: newSourceText.get(standing,) ?? '',
        path: standing,
      },),
      folder: folder.replace(
        /^src\//u,
        '',
      ),
      sourceRoot,
      crateRoot,
      folderPaths,
    },)) continue;
    files.push(standing,);
  }
  return files.toSorted();
}
