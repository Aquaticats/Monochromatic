/**
 One line of the allow list, rewritten for the move by the branch its first word names, and the proof each line a fan-out adds
 owes.
 */

import type {
  FilePlacement,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  namesGroupOfAFolderInsideTheMovedOne,
} from './native-source-folder-move-a-folder-named-in-the-allow-list.ts';
import {
  splitUseLine,
  useProof,
  namesGroupProof,
} from './native-source-folder-move-a-use-that-proves-a-line.ts';
import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  summaryMissingLines,
} from './native-source-folder-move-summary-missing-lines.ts';
import {
  targetUsesFolder,
  shelvesOfTheMove,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  foldersUsed,
  usesFolder,
} from './native-source-folder-move-the-links-of-a-move.ts';
import {
  folderAfterTheMove,
  targetsOf,
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type MovedPath,
  type AddedAllowLine,
  SourceFolderMoveRefusal,
} from './native-source-folder-move-types.ts';

/**
 The lines one allow-list line becomes, or nothing when the line does not name the moved folder.

 A line names the folder only as a whole path segment of its own words, so `link
 src/worktree_clone_removal_cancel/uses/testing` names the folder `worktree_clone_removal_cancel` and no part of it is the
 folder `worktree`.

 @param options - the line, the old folder's name, the placement, the links, both readings of the sources, the group
 record and the indexes a split answered

 @returns the lines it becomes, with the added ones and their proofs, or nothing when it names neither the folder nor a
 file of it

 @throws SourceFolderMoveRefusal when the line names the folder in a shape the tool does not rewrite

 @example
 ```ts
 const next = allowLine({ line, oldFolder, answer, links, oldSourceText, newSourceText });
 ```
 */
export function allowLine({
  line,
  oldFolder,
  sourceFolder,
  placements,
  links,
  oldSourceText,
  newSourceText,
  folderPaths,
  modulePaths,
  crateRoot,
  sourceRoot,
  group,
  splitIndexes,
  levelTake,
}: {
  readonly line: string;
  readonly oldFolder: string;
  readonly sourceFolder: string;
  readonly placements: readonly FilePlacement[];
  readonly links: readonly MovedPath[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly newSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly modulePaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly levelTake: boolean;
},): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[]
} | undefined {
  /**
   The old folder's path as the allow list spells it, which is relative to the package.
   */
  const oldPath: string = `src/${sourceFolder}`;
  /**
   Whether one of the line's own words is the folder's path or stands under it.
   */
  if (!line.split(' ',)
    .some(function namesTheFolder(word): boolean {
      return (word === oldPath) || word.startsWith(`${oldPath}/`,);
    },)) return undefined;
  const words: readonly string[] = line.split(' ',);
  /**
   Whether both ends of a two-ended line are the moved folder itself: the rule reads a use inside one folder as no folder
   dependency at all, so no line can tolerate it and the split writes none for it.
   */
  if (((words[0] === 'uses') || (words[0] === 'missing-link'))
    && (wordOf({
      words,
      position: 1,
    },) === oldPath)
    && (words.at(-1,) === oldPath)) return {
      lines: [],
      added: [],
    };
  /**
   The target folders this move writes, each once.
   */
  const eachTarget: readonly string[] = targetsOf({ placements, },);
  /**
   The folders each target folder's moved files use after the move, which a `missing-link` line is rewritten by.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements,
    newSourceText,
    oldFolder,
  },);
  if ((words[0] === 'missing-link') && (words[2] === '->')
    && (words[3] === oldPath)) {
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
  if ((words[0] === 'missing-link') && (words[2] === '->')
    && (words[1] === oldPath)) {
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
  if ((words[0] === 'missing-link') && (words[2] === oldPath)) {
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
  const second: string = words.length > 1 ? wordOf({
    words,
    position: 1,
  },) : '';
  if ((words[0] === 'link') && second.startsWith(`${oldPath}/uses/`,)) {
    const entry: string = second.slice(`${oldPath}/uses/`.length,);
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
    const lines: readonly string[] = targets.map(function one(target): string {
      return [
        `link`,
        `src/${folderPaths.get(target,) ?? target}/uses/${entry}`,
        ...words.slice(2,),
      ].join(' ',);
    },);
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
  if ((words[0] === 'link') && second.endsWith(`/uses/${oldFolder}`,)) {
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
    const lines: readonly string[] = renamed.map(function one(link): string {
      return link.line;
    },);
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
  if ((words[0] === 'uses') && (words.length === 4)
    && (wordOf({
      words,
      position: 2,
    },) === '->')
    && (wordOf({
      words,
      position: 3,
    },) === oldPath)) {
    return splitUseLine({
      other: second,
      placements,
      oldSourceText,
      movedEnd: 'right',
      folderPaths,
      crateRoot,
      splitIndexes,
      sourceRoot,
      levelTake,
    },);
  }
  if ((words[0] === 'uses') && (words.length === 4)
    && (wordOf({
      words,
      position: 2,
    },) === '->')
    && (second === oldPath)) {
    return splitUseLine({
      other: wordOf({
        words,
        position: 3,
      },),
      placements,
      oldSourceText,
      movedEnd: 'left',
      folderPaths,
      crateRoot,
      splitIndexes,
      sourceRoot,
      levelTake,
    },);
  }
  if ((words[0] === 'names-group') && second.startsWith(`${oldPath}/`,)) {
    return namesGroupOfAFolderInsideTheMovedOne({
      words,
      oldPath,
      sourceFolder,
      placements,
      newSourceText,
      folderPaths,
      crateRoot,
      sourceRoot,
      levelTake,
    },);
  }
  if ((words[0] === 'names-group') && (second === oldPath)) {
    /**
     The group the line's folder names, as its path under `src/`.
     */
    const groupPath: string = wordOf({
      words,
      position: 2,
    },)
      .replace(
      /^src\//u,
      '',
      );
    /**
     The one target the folder takes, whose own path the line is renamed to.
     */
    const each: readonly string[] = targetsOf({ placements, },);
    const only: string | undefined = each.length === 1 ? each[0] : undefined;
    if (only !== undefined) {
      return {
        lines: [[
          `names-group`,
          `src/${folderPaths.get(only,) ?? only}`,
          ...words.slice(2,),
        ].join(' ',),],
        added: [],
      };
    }
    /**
     One line for each target folder whose moved files name the group itself, each with the file that named it.

     A folder that names a group is a finding of its own, so a target folder whose files name the group keeps the
     finding under its own name, and a target folder whose files do not name it carries none.
     */
    const kept: string[] = [];
    const proofs: AddedAllowLine[] = [];
    for (const target of each) {
      const proof: {
        readonly usedBy: readonly string[];
        readonly stoodBefore: readonly string[]
      } = namesGroupProof({
        placements,
        oldSourceText,
        target,
        groupPath,
        crateRoot,
        sourceRoot,
      },);
      if (proof.usedBy
        .length
        === 0) continue;
      const next: string = [
        `names-group`,
        `src/${folderPaths.get(target,) ?? target}`,
        ...words.slice(2,),
      ].join(' ',);
      kept.push(next,);
      proofs.push({
        line: next,
        usedBy: proof.usedBy,
        stoodBefore: proof.stoodBefore,
      },);
    }
    return {
      lines: kept,
      added: proofs,
    };
  }
  if ((words[0] === 'names-group') && (wordOf({
    words,
    position: 2,
  },) === oldPath)) {
    /**
     The one folder each target folder this move writes stands under, which is a shelf the group folder becomes. A group
     folder whose files land under several shelves becomes each of them, so the line becomes one per shelf.
     */
    const groupShelves: readonly string[] = shelvesOfTheMove({
      placements,
      folderPaths,
    },);
    if (groupShelves.length > 0) {
      /**
       The line's other end, which follows the source root's level as every other folder line does.
       */
      const otherAfter: string = folderAfterTheMove({
        path: wordOf({
          words,
          position: 1,
        },),
        levelTake,
        sourceRoot,
      },);
      return {
        lines: groupShelves.map(function each(shelf): string {
          return [
            'names-group',
            otherAfter,
            `src/${shelf}`,
            ...words.slice(3,),
          ].join(' ',);
        },),
        added: [],
      };
    }
  }
  if ((words[0] === 'summary-missing') && (second === oldPath)) {
    /**
     The shelves the group folder becomes, which is one line each: the summary of a shelf that took the group's files owes
     its own link, and a group whose files land under two shelves leaves two summaries.
     */
    const shelves: readonly string[] = shelvesOfTheMove({
      placements,
      folderPaths,
    },);
    if (shelves.length > 0) {
      return {
        lines: shelves.map(function each(shelf): string {
          return [
            'summary-missing',
            `src/${shelf}`,
            ...words.slice(2,),
          ].join(' ',);
        },),
        added: [],
      };
    }
  }
  if ((words[0] === 'summary-missing') && (words[2] === oldPath)) {
    return summaryMissingLines({
      words,
      group: words[1] ?? '',
      placements,
      oldSourceText,
      folderPaths,
      crateRoot,
      sourceRoot,
      groupRecord: group,
      splitIndexes,
      levelTake,
    },);
  }
  if ((words[0] === 'group-file') && (second === oldPath)) {
    /**
     The file the group folder holds, as the line names it.
     */
    const file: string = wordOf({
      words,
      position: 2,
    },);
    /**
     Where the move sends that file, and nothing when the file is no part of this move.
     */
    const placement: FilePlacement | undefined = placements.find(function isFile(entry): boolean {
      return entry.source === `${sourceFolder}/${file}`;
    },);
    if ((placement === undefined) || (placement.source === placement.target)) {
      return {
        lines: [line,],
        added: [],
      };
    }
    return {
      lines: [],
      added: [],
    };
  }
  if ((words[0] === 'unused-link') && second.startsWith(`${oldPath}/uses/`,)) {
    /**
     A link the moved folder held and nothing used. The move writes a link only where a target folder's files use its
     entry, so no target folder carries an unused one.
     */
    return {
      lines: [],
      added: [],
    };
  }
  if ((words[0] === 'glob') && second.startsWith(`${oldPath}/`,)) {
    const file: string = second.slice(`${oldPath}/`.length,);
    const placement: FilePlacement | undefined = placements.find(function isFile(entry): boolean {
      return lastSegment({ path: entry.source, },) === file;
    },);
    if (placement === undefined) return undefined;
    return {
      lines: [[
        `glob`,
        `src/${placement.target}`,
        ...words.slice(2,),
      ].join(' ',),],
      added: [],
    };
  }
  if (((words[0] === 'uses') || (words[0] === 'missing-link')) && (words[2] === '->')
    && (words.length === 4)) {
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
  }
  throw new SourceFolderMoveRefusal(
    anAllowListLineTheMoveCannotWrite({
      line,
      word: oldPath,
    }),
  );
}

/**
 One fan-out's lines, with the file pair that proves each line beyond the first.

 The first line takes the old line's place, so its finding is answered where it stands: the link or the use it records is the
 one the move wrote. Each line beyond the first is a line the list gains, and the list takes no line for a use the tree did
 not hold: a fan-out whose pair stands only in a test file or under `#[cfg(test)]` proves nothing, and that line is dropped
 rather than written without a pair.

 @param options - the lines the fan-out wrote, and the proof of each in the same order

 @returns the lines the list keeps, and each line beyond the first with its proof

 @example
 ```ts
 const proved = provedAllowLines({ lines, proofs });
 ```
 */
function provedAllowLines({
  lines,
  proofs,
}: {
  readonly lines: readonly string[];
  readonly proofs: readonly {
    readonly usedBy: readonly string[];
    readonly stoodBefore: readonly string[]
  }[];
},): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[]
} {
  /**
   The line that takes the old line's place, and nothing when the fan-out wrote none.
   */
  const first: string | undefined = lines[0];
  /**
   Each line beyond the first whose pair proves it, with that pair.
   */
  const proved: readonly {
    readonly line: string;
    readonly proof: {
      readonly usedBy: readonly string[];
      readonly stoodBefore: readonly string[]
    }
  }[] = lines.slice(1,)
    .flatMap(function one(
      line,
      position
    ): readonly {
      readonly line: string;
      readonly proof: {
        readonly usedBy: readonly string[];
        readonly stoodBefore: readonly string[]
      }
    }[] {
      const proof = proofs[position + 1];
      if ((proof === undefined) || (proof.usedBy
        .length
        === 0)) return [];
      return [{
        line,
        proof,
      },];
    },);
  return {
    lines: first === undefined ? [] : [
      first,
      ...proved.map(function line(one): string {
        return one.line;
      },),
    ],
    added: proved.map(function added(one): AddedAllowLine {
      return {
        line: one.line,
        usedBy: one.proof
          .usedBy,
        stoodBefore: one.proof
          .stoodBefore,
      };
    },),
  };
}

/**
 Whether a line the move reads may stand as the text the move would write for it.

 A line whose text does not change records the use it recorded where it stood, so it stands without a pair to prove it:
 a move of the folder that holds the line's ends carries no file of them, and the line as it is says what it said. A line
 whose text changes is written only where a file pair of the tree proves the use the new line records.

 @param options - the line as it stood, the line the move would write, and the pair's proof

 @returns whether the move writes the line

 @example
 ```ts
 lineMayStand({ stood: 'missing-link a -> b', next: 'missing-link a -> b', proof: { usedBy: [], stoodBefore: [] } }); // true
 ```
 */
function lineMayStand({
  stood,
  next,
  proof
}: {
  readonly stood: string;
  readonly next: string;
  readonly proof: { readonly usedBy: readonly string[]; };
},): boolean {
  return (next === stood) || (proof.usedBy
    .length
    > 0);
}

/**
 The words a line of the allow list the move cannot write is refused with.

 A line of the list records a use, a missing link or a name of a group, and the move rewrites it only where it can say
 what the line becomes. A line it cannot write stops the move before its first write, with the line's whole text and the
 folder its words name, and with the two ways a person writes it: by hand, for the folder the use lands in, or by moving
 the folder the line names as a folder of its own.

 @param options - the line as the list held it, and the folder its words name in a shape the move does not rewrite

 @returns the sentence the move stops with

 @example
 ```ts
 anAllowListLineTheMoveCannotWrite({ line: 'missing-link a -> b', word: 'b' }); // a refusal naming both
 ```
 */
export function anAllowListLineTheMoveCannotWrite({
  line,
  word
}: {
  readonly line: string;
  readonly word: string;
},): string {
  return `'layout-allow-list/folder-rule.txt' holds the line '${line}', which names '${word}' in a shape this tool does not rewrite: no file pair of the tree proves the use the line records, so write the line by hand for the folder its use lands in, or move the folder the line names as a folder of its own`;
}
