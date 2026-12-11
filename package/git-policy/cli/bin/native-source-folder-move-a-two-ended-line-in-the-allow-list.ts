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
import type {
  AddedAllowLine,
  AllowLineAnswer,
  AllowLineContext,
} from './native-source-folder-move-types.ts';

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param line - the line, the words it is read as, and the move's own records

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's
 */
export function aTwoEndedLineWithANestedEnd({
  line,
  sourceFolder,
  placements,
  oldSourceText,
  folderPaths,
  crateRoot,
  sourceRoot,
  splitIndexes,
  words,
  oldPath,
}: AllowLineContext,): AllowLineAnswer {
    /**
     Each end of the line, as the line writes it: a word spelling the moved folder or a folder inside it is an end this
     move carries.
     */
  const left: string = words[1] ?? '';
  const right: string = words[3] ?? '';
  const leftIsInside: boolean = left.startsWith(`${oldPath}/`,);
  const rightIsInside: boolean = right.startsWith(`${oldPath}/`,);
  if (leftIsInside || rightIsInside) {
      /**
       One end names a folder inside the moved one, which this move carries with the folder that holds it, and the other
       stands where it is: the line becomes one for each target folder the nested folder's files take, and the
       reconciliation writes the final pair from the folder graph.
       */
    const movedEnd: 'left' | 'right' = leftIsInside ? 'left' : 'right';
    const nested: string = (leftIsInside ? left : right).slice(oldPath.length + 1,);
    const nestedPlacements: readonly FilePlacement[] = placements.filter(function isInTheNestedFolder(placement): boolean {
      return placement.source
        .startsWith(`${sourceFolder}/${nested}/`,);
    },);
    const other: string = leftIsInside ? right : left;
    const folder: string = other.replace(
      /^src\//u,
      '',
    );
      /**
       The line each target folder the nested folder's files take needs, the first taking the old line's place and the
       rest reported as added with the pair that proves them.
       */
    const written: string[] = [];
    const added: AddedAllowLine[] = [];
    for (const target of targetsOf({ placements: nestedPlacements, },)) {
      const named: string = `src/${folderPaths.get(target,) ?? target}`;
      const next: string = movedEnd === 'right' ? `${words[0]} ${other} -> ${named}` : `${words[0]} ${named} -> ${other}`;
      const proof: {
        readonly usedBy: readonly string[];
        readonly stoodBefore: readonly string[]
      } = useProof({
        placements: nestedPlacements,
        oldSourceText,
        folder,
        target,
        movedEnd,
        crateRoot,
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
  return undefined;
}
