/**
 A \`uses\` or \`missing-link\` line whose one end stands inside the moved folder, which the move carries with the folder that
 holds it: the line becomes one for each target folder the nested folder's files take.
 */

import { lineMayStand, } from './native-source-folder-move-the-proof-of-an-allow-list-line.ts';
import { useProof, } from './native-source-folder-move-a-use-that-proves-a-line.ts';
import { targetsOf, } from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  NO_ALLOW_LINE_ANSWER,
  type AddedAllowLine,
  type AllowLineAnswer,
  type AllowLineContext,
} from './native-source-folder-move-types.ts';

/**
 The position of a line's second end among its words, which stands after the arrow a two-ended line writes.
 */
const THE_FOURTH_WORD = 3;

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param line - the line as the list writes it

 @param sourceFolder - the source folder's path under `src/`

 @param placements - every placed file, with the rule that placed it

 @param oldSourceText - every source file's text before the move, keyed by its path under the crate's root

 @param folderPaths - the path each target folder has after the move


 @param sourceRoot - the crate's source root under `src/`

 @param splitIndexes - each index the folder's own index was split into

 @param words - the line's words, split on single spaces

 @param oldPath - the old folder's path as the allow list spells it

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aTwoEndedLineWithANestedEnd(context);
 ```
 */
export function aTwoEndedLineWithANestedEnd({
  line,
  sourceFolder,
  placements,
  oldSourceText,
  folderPaths,

  sourceRoot,
  splitIndexes,
  words,
  oldPath,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
    /**
     Each end of the line, as the line writes it: a word spelling the moved folder or a folder inside it is an end this
     move carries.
     */
  const left: string = words[1] ?? '';
  /**
   The line's other end, as the line writes it.
   */
  const right: string = words[THE_FOURTH_WORD] ?? '';
  /**
   Whether the line's first end names a folder inside the moved one.
   */
  const leftIsInside: boolean = left.startsWith(`${oldPath}/`,);
  /**
   Whether the line's second end names a folder inside the moved one.
   */
  const rightIsInside: boolean = right.startsWith(`${oldPath}/`,);
  if (leftIsInside || rightIsInside) {
      /**
       One end names a folder inside the moved one, which this move carries with the folder that holds it, and the other
       stands where it is: the line becomes one for each target folder the nested folder's files take, and the
       reconciliation writes the final pair from the folder graph.
       */
    /**
     Which end of the line the moved folder carries.
     */
    const movedEnd: 'left' | 'right' = leftIsInside ? 'left' : 'right';
    /**
     The folder inside the moved one, as a path below the old folder.
     */
    const nested: string = (leftIsInside ? left : right).slice(oldPath.length + 1,);
    /**
     Every file of the nested folder, which the line's target folders are read from.
     */
    const nestedPlacements: readonly FilePlacement[] = placements.filter(function isInTheNestedFolder(placement): boolean {
      return placement.source
        .startsWith(`${sourceFolder}/${nested}/`,);
    },);
    /**
     The line's end that this move carries nowhere, as the line writes it.
     */
    const other: string = leftIsInside ? right : left;
    /**
     The same end as its path under `src/`.
     */
    const folder: string = other.startsWith('src/',) ? other.slice('src/'.length,) : other;
      /**
       The line each target folder the nested folder's files take needs, the first taking the old line's place and the
       rest reported as added with the pair that proves them.
       */
    const written: string[] = [];
    /**
     Each line the fan-out adds, with the file pair that proves it.
     */
    const added: AddedAllowLine[] = [];
    for (const target of targetsOf({ placements: nestedPlacements, },)) {
      /**
       The target folder's own path under `src/`.
       */
      const named: string = `src/${folderPaths.get(target,) ?? target}`;
      /**
       The line as this target folder writes it.
       */
      const next: string = movedEnd === 'right' ? `${words[0]} ${other} -> ${named}` : `${words[0]} ${named} -> ${other}`;
      /**
       The files that make the use, with the place each stood at before the move.
       */
      const proof: {
        readonly usedBy: readonly string[];
        readonly stoodBefore: readonly string[]
      } = useProof({
        placements: nestedPlacements,
        oldSourceText,
        folder,
        target,
        movedEnd,

        splitIndexes,
        sourceRoot,
      },);
      if (!lineMayStand({
        stood: line,
        next,
        proof,
      },)) continue;
      if (written.length === 0) {
        written.push(next,);
        continue;
      }
      written.push(next,);
      added.push({
        line: next,
        usedBy: proof.usedBy,
        stoodBefore: proof.stoodBefore,
      },);
    }
    if (written.length > 0) {
      return {
        lines: written,
        added,
      };
    }
  }
  return NO_ALLOW_LINE_ANSWER;
}
