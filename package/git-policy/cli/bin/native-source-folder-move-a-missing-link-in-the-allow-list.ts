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
 One branch of the folder rule's allow list, rewritten for the move.

 @param line - the line, the words it is read as, and the move's own records

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's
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
  const folder: string = other.replace(
    /^src\//u,
    '',
  );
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
 One branch of the folder rule's allow list, rewritten for the move.

 @param line - the line, the words it is read as, and the move's own records

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's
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
  const other: string = words[3] ?? '';
    /**
     The folder that use is made of, as its path under `src/` is written.
     */
  const folder: string = other.replace(
    /^src\//u,
    '',
  );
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
  const lines: readonly string[] = open.map(function one(target): string {
    return `missing-link src/${folderPaths.get(target,) ?? target} -> ${other}`;
  },);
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
 One branch of the folder rule's allow list, rewritten for the move.

 @param line - the line, the words it is read as, and the move's own records

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's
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
  const folder: string = wordOf({
    words,
    position: 1,
  },)
    .replace(
    /^src\//u,
    '',
    );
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
  const open: readonly string[] = targets.filter(function notLinked(target): boolean {
    return !links.some(function linkHere(link): boolean {
      return link.to === `${words[1]}/uses/${target}`;
    },);
  },);
  if (open.length === 0) return {
    lines: [],
    added: [],
  };
  const lines: readonly string[] = open.map(function one(target): string {
    return `missing-link ${words[1]} -> src/${folderPaths.get(target,) ?? target}`;
  },);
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
