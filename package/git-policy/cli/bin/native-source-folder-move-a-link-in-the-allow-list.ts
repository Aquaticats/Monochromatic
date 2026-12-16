/**
 The \`link\` and \`glob\` lines of the folder rule's allow list, rewritten for the move: the link a target folder writes in
 place of one the moved folder held, the links the move renames, and the glob a moved file answers.
 */

import {
  lastSegment,
  targetsOf
} from './native-source-folder-move-the-path-of-each-move.ts';
import { provedAllowLines, } from './native-source-folder-move-the-proof-of-an-allow-list-line.ts';
import {
  useProof,
} from './native-source-folder-move-a-use-that-proves-a-line.ts';
import {
  foldersUsed,
} from './native-source-folder-move-the-links-of-a-move.ts';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  NO_ALLOW_LINE_ANSWER,
  type AllowLineAnswer,
  type AllowLineContext,
} from './native-source-folder-move-types.ts';

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param oldFolder - the old folder's own name

 @param placements - every placed file, with the rule that placed it

 @param oldSourceText - every source file's text before the move, keyed by its path under the crate's root

 @param newSourceText - every source file's text after the move, keyed by the path it stood at

 @param folderPaths - the path each target folder has after the move


 @param sourceRoot - the crate's source root under `src/`

 @param splitIndexes - each index the folder's own index was split into

 @param words - the line's words, split on single spaces

 @param oldPath - the old folder's path as the allow list spells it

 @param second - the line's second word

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aLinkOutOfTheMovedFolder(context);
 ```
 */
export function aLinkOutOfTheMovedFolder({
  oldFolder,
  placements,
  oldSourceText,
  newSourceText,
  folderPaths,

  sourceRoot,
  splitIndexes,
  words,
  oldPath,
  second,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
  /**
   The folder the link stands for, as the line's own second word names it after `uses/`.
   */
  const entry: string = second.slice(`${oldPath}/uses/`.length,);
  /**
   The target folders whose files use that folder.
   */
  const targets: readonly string[] = targetsOf({ placements, },)
    .filter(function usedHere(target): boolean {
      return foldersUsed({
        placements,
        newSourceText,
        oldFolder,
      },)
        .get(target,)
        ?.has(entry,)
        === true;
    },);
  /**
   The link line each target folder writes in place of the one the moved folder held.
   */
  const lines: readonly string[] = targets.map(function one(target): string {
    return [
      `link`,
      `src/${folderPaths.get(target,) ?? target}/uses/${entry}`,
      ...words.slice(2,),
    ].join(' ',);
  },);
  /**
   The file pair that proves each new line's use, in the order of the lines.
   */
  const proofs: readonly {
    readonly usedBy: readonly string[];
    readonly stoodBefore: readonly string[]
  }[] = targets.map(function proofOf(target: string) {
    return useProof({
      placements,
      oldSourceText,
      folder: entry,
      target,
      movedEnd: 'left',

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

 @param oldFolder - the old folder's own name

 @param placements - every placed file, with the rule that placed it

 @param links - every link the move renames, both ends

 @param oldSourceText - every source file's text before the move, keyed by its path under the crate's root

 @param folderPaths - the path each target folder has after the move


 @param sourceRoot - the crate's source root under `src/`

 @param splitIndexes - each index the folder's own index was split into

 @param words - the line's words, split on single spaces

 @param second - the line's second word

 @param eachTarget - the target folders this move writes, each once

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aLinkIntoTheMovedFolder(context);
 ```
 */
export function aLinkIntoTheMovedFolder({
  oldFolder,
  placements,
  links,
  oldSourceText,
  folderPaths,

  sourceRoot,
  splitIndexes,
  words,
  second,
  eachTarget,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
    /**
     Each link the move renames, with the target folder it lands in.
     */
  const renamed: readonly {
    readonly line: string;
    readonly target: string
  }[] = links
    .filter(function fromThatFolder(link): boolean {
      return link.from === second;
    },)
    .map(function one(link): {
      readonly line: string;
      readonly target: string
    } {
      return {
        line: [
          `link`,
          link.to,
          ...words.slice(2,),
        ].join(' ',),
        target: eachTarget.find(function landsThere(target): boolean {
          return link.to === `src/${folderPaths.get(target,) ?? target}/uses/${oldFolder}`;
        },) ?? '',
      };
    },);
  /**
   The renamed link line each moved link becomes.
   */
  const lines: readonly string[] = renamed.map(function one(link): string {
    return link.line;
  },);
  /**
   The file pair that proves each renamed line's use, in the order of the lines.
   */
  const proofs: readonly {
    readonly usedBy: readonly string[];
    readonly stoodBefore: readonly string[]
  }[] = renamed.map(function proofOf(link: {
    readonly line: string;
    readonly target: string
  }) {
    return useProof({
      placements,
      oldSourceText,
      folder: second.slice(
        0,
        -`/uses/${oldFolder}`.length,
      ),
      target: link.target,
      movedEnd: 'right',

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

 @param placements - every placed file, with the rule that placed it

 @param words - the line's words, split on single spaces

 @param oldPath - the old folder's path as the allow list spells it

 @param second - the line's second word

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aGlobLineOfTheMovedFolder(context);
 ```
 */
export function aGlobLineOfTheMovedFolder({
  placements,
  words,
  oldPath,
  second,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
  /**
   The glob's own file name, as the line writes it after the old folder's path.
   */
  const file: string = second.slice(`${oldPath}/`.length,);
  /**
   The placement of the moved file the glob names, and nothing when no moved file holds that name.
   */
  const placement = placements.find(function isFile(entry): boolean {
    return lastSegment({ path: entry.source, },) === file;
  },);
  if (placement === undefined) return NO_ALLOW_LINE_ANSWER;
  return {
    lines: [[
      `glob`,
      `src/${placement.target}`,
      ...words.slice(2,),
    ].join(' ',),],
    added: [],
  };
}
