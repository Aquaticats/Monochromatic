/**
 The \`missing-link\` lines of the folder rule's allow list, rewritten for the move: the ones the move writes for a folder the
 moved folder uses, the ones it writes for the folders its files' new folders use, and the one a line beside the moved folder
 becomes.
 */

import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  folderAfterTheMove,
  targetsOf,
} from './native-source-folder-move-the-path-of-each-move.ts';
import { provedAllowLines, } from './native-source-folder-move-the-proof-of-an-allow-list-line.ts';
import {
  useProof,
} from './native-source-folder-move-a-use-that-proves-a-line.ts';
import {
  foldersUsed,
  usesFolder,
} from './native-source-folder-move-the-links-of-a-move.ts';
import { targetUsesFolder, } from './native-source-folder-move-the-folders-a-line-names.ts';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import type {
  AllowLineAnswer,
  AllowLineContext,
} from './native-source-folder-move-types.ts';

/**
 The front every path under the crate's sources carries, which a line of the list writes and a module path does not.
 */
const SOURCE_PREFIX = 'src/';

/**
 The index of a `missing-link` line's third word, which the folder it uses stands at.
 */
const THIRD_WORD = 3;

/**
 One path under the crate's sources without the front the list writes it with.

 @param path - the path a line of the list names

 @returns the path as a module path spells it, which carries no `src/`

 @example
 ```ts
 withoutTheSrcPrefix('src/invocation'); // 'invocation'
 ```
 */
function withoutTheSrcPrefix(path: string,): string {
  return path.startsWith(SOURCE_PREFIX,) ? path.slice(SOURCE_PREFIX.length,) : path;
}

/**
 One branch of the folder rule's allow list, rewritten for the move, for a missing link the moved folder's own files use.

 @param placements - the files the move places

 @param links - every link the move writes

 @param oldSourceText - every source file's text before the move

 @param newSourceText - every source file's text after the move

 @param folderPaths - the path each target folder has after the move

 @param modulePaths - the segments each target folder is named by after the move

 @param crateRoot - the crate's root

 @param sourceRoot - the source root the crate's sources stand below

 @param splitIndexes - the indexes a split folder answered

 @param levelTake - whether the move takes the source root's level

 @param words - the line's own words

 @param eachTarget - every target folder this move writes

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aMissingLinkTheMovedFolderUses(context); // one line per target folder whose files use the folder
 ```
 */
export function aMissingLinkTheMovedFolderUses({
  placements,
  links,
  oldSourceText,
  newSourceText,
  folderPaths,
  modulePaths,
  crateRoot,
  sourceRoot,
  splitIndexes,
  levelTake,
  words,
  eachTarget,
}: AllowLineContext,): AllowLineAnswer {
    /**
     The folder the missing link stands for, which the line names first.
     */
  const other: string = words[1] ?? '';
    /**
     The folder the link comes from, as its path under `src/` is written.
     */
  const folder: string = withoutTheSrcPrefix(other,);
    /**
     The target folders whose files that folder uses, and whose link the move has not written.
     */
  const open: readonly string[] = eachTarget.filter(function usedHere(target): boolean {
    if (!usesFolder({
      newSourceText,
      folder,
      target,
      modulePaths,
    },)) return false;
      /**
       A target folder whose own path is the other end's path makes a use inside one folder, which no line tolerates.
       */
    if (`src/${folderPaths.get(target,) ?? target}` === folderAfterTheMove({
      path: other,
      levelTake,
      sourceRoot,
    },)) return false;
    return !links.some(function linkHere(link): boolean {
      return link.to === `${other}/uses/${target}`;
    },);
  },);
    /**
     The line each target folder's own finding is written as.
     */
  const lines: readonly string[] = open.map(function one(target): string {
    return `missing-link ${other} -> src/${folderPaths.get(target,) ?? target}`;
  },);
  return provedAllowLines({
    lines,
    proofs: open.map(function proofOf(target: string) {
      return useProof({
        placements,
        oldSourceText,
        folder,
        target,
        movedEnd: 'right',
        crateRoot,
        splitIndexes,
        sourceRoot,
      },);
    },),
  },);
}

/**
 One branch of the folder rule's allow list, rewritten for the move, for a missing link that uses the moved folder.

 @param placements - the files the move places

 @param links - every link the move writes

 @param oldSourceText - every source file's text before the move

 @param newSourceText - every source file's text after the move

 @param folderPaths - the path each target folder has after the move

 @param crateRoot - the crate's root

 @param sourceRoot - the source root the crate's sources stand below

 @param splitIndexes - the indexes a split folder answered

 @param levelTake - whether the move takes the source root's level

 @param words - the line's own words

 @param eachTarget - every target folder this move writes

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aMissingLinkThatUsesTheMovedFolder(context); // one line per target folder that uses the folder
 ```
 */
export function aMissingLinkThatUsesTheMovedFolder({
  placements,
  links,
  oldSourceText,
  newSourceText,
  folderPaths,
  crateRoot,
  sourceRoot,
  splitIndexes,
  levelTake,
  words,
  eachTarget,
}: AllowLineContext,): AllowLineAnswer {
    /**
     The folder the moved folder's files use, as the line names it last.
     */
  const other: string = wordOf({
    words,
    position: THIRD_WORD,
  },);
    /**
     The folder that use is made of, as its path under `src/` is written.
     */
  const folder: string = withoutTheSrcPrefix(other,);
    /**
     The target folders whose files use that folder, and whose link the move has not written.
     */
  const open: readonly string[] = eachTarget.filter(function usedHere(target): boolean {
    if (!targetUsesFolder({
      placements,
      newSourceText,
      target,
      folder,
      crateRoot,
      folderPaths,
      sourceRoot,
    },)) return false;
      /**
       A target folder whose own path is the other end's path makes a use inside one folder, which no line tolerates.
       */
    if (`src/${folderPaths.get(target,) ?? target}` === folderAfterTheMove({
      path: other,
      levelTake,
      sourceRoot,
    },)) return false;
    return !links.some(function linkHere(link): boolean {
      return link.to === `src/${folderPaths.get(target,) ?? target}/uses/${folder}`;
    },);
  },);
  /**
   One line for each target folder whose files use the folder.
   */
  const lines: readonly string[] = open.map(function one(target): string {
    return `missing-link src/${folderPaths.get(target,) ?? target} -> ${other}`;
  },);
  /**
   The file pair that proves each line.
   */
  /**
   The file pair that proves each line.
   */
  const proofs: readonly {
    readonly usedBy: readonly string[];
    readonly stoodBefore: readonly string[]
  }[] = open.map(function proofOf(target: string) {
    return useProof({
      placements,
      oldSourceText,
      folder,
      target,
      movedEnd: 'left',
      crateRoot,
      splitIndexes,
      sourceRoot,
    },);
  },);
  return provedAllowLines({
    lines,
    proofs
  });
}

/**
 One branch of the folder rule's allow list, rewritten for the move, for a missing link whose folder end stands beside the moved folder.

 @param placements - the files the move places

 @param links - every link the move writes

 @param oldSourceText - every source file's text before the move

 @param newSourceText - every source file's text after the move

 @param folderPaths - the path each target folder has after the move

 @param modulePaths - the segments each target folder is named by after the move

 @param crateRoot - the crate's root

 @param sourceRoot - the source root the crate's sources stand below

 @param splitIndexes - the indexes a split folder answered

 @param levelTake - whether the move takes the source root's level

 @param words - the line's own words

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aMissingLinkBesideTheMovedFolder(context); // one line per target folder the folder's files stand in
 ```
 */
export function aMissingLinkBesideTheMovedFolder({
  placements,
  links,
  oldSourceText,
  newSourceText,
  folderPaths,
  modulePaths,
  crateRoot,
  sourceRoot,
  splitIndexes,
  levelTake,
  words,
}: AllowLineContext,): AllowLineAnswer {
  /**
   The folder the line's first word names, as its path under `src/` is written.
   */
  const folder: string = withoutTheSrcPrefix(wordOf({
    words,
    position: 1,
  },),);
  /**
   Each target folder whose files use the folder, the folder's own target aside.
   */
  const targets: readonly string[] = targetsOf({ placements, },)
    .filter(function usedHere(target): boolean {
      if (!usesFolder({
        newSourceText,
        folder,
        target,
        modulePaths,
      },)) return false;
      /**
       A target folder whose own path is the other end's path makes a use inside one folder, which no line tolerates.
       */
      return `src/${folderPaths.get(target,) ?? target}` !== folderAfterTheMove({
        path: wordOf({
          words,
          position: 1,
        },),
        levelTake,
        sourceRoot,
      },);
    },);
  /**
   Each of those target folders whose link the move has not written.
   */
  const open: readonly string[] = targets.filter(function notLinked(target): boolean {
    return !links.some(function linkHere(link): boolean {
      return link.to === `${words[1]}/uses/${target}`;
    },);
  },);
  if (open.length === 0) return {
    lines: [],
    added: [],
  };
  /**
   One line for each target folder the folder's files stand in.
   */
  const lines: readonly string[] = open.map(function one(target): string {
    return `missing-link ${words[1]} -> src/${folderPaths.get(target,) ?? target}`;
  },);
  /**
   The file pair that proves each line.
   */
  const proofs: readonly {
    readonly usedBy: readonly string[];
    readonly stoodBefore: readonly string[]
  }[] = open.map(function proofOf(target: string) {
    return useProof({
      placements,
      oldSourceText,
      folder,
      target,
      movedEnd: 'left',
      crateRoot,
      splitIndexes,
      sourceRoot,
    },);
  },);
  return provedAllowLines({
    lines,
    proofs
  });
}
