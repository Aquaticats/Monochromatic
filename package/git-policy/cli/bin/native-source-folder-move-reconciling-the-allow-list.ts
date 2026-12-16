/**
 The second read of the allow list's lines, written against the folders the move leaves and the loop it makes visible.
 */

import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  type postMoveFolderGraph,
  reachesBack,
} from './native-source-folder-move-the-allow-list-graph.ts';
import {
  anAllowListLineTheMoveCannotWrite,
} from './native-source-folder-move-the-proof-of-an-allow-list-line.ts';
import {
  withoutLevel,
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  type AddedAllowLine,
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

//region The words of a two-ended line

/**
 The index of a `uses` or `missing-link` line's second folder end, which its arrow stands before.
 */
const THIRD_WORD = 3;

/**
 The fewest words a two-ended line writes: its keyword, its two ends and the arrow between them.
 */
const WORDS_OF_A_TWO_ENDED_LINE = 3;

//endregion The words of a two-ended line

/**
 Refuses every line the list would hold that names a path under the folder this move carries away and that no file stands
 under after the move.

 A line of the list may name a folder, a file or a link, and every word of it names something the tree holds: a word that
 names the folder the move empties is a line whose finding no longer stands, and a shape the tool cannot write. The move
 refuses it with the line's own text before its first write, so a later sweep stops on it rather than leaving it.

 @param lines - the lines the list would hold

 @param stoodOn - the line of the list each of them stands on

 @param placements - the move's placements

 @param removed - the paths the move removes

 @param oldSourceText - every source file's text before the move

 @param oldPath - the folder the move carries away, as the list spells it

 @param levelTake - whether the move takes the source root's own level

 @param sourceRoot - the source root the crate's sources stand below

 @throws SourceFolderMoveRefusalError when a line names a path under the moved folder that no file stands under after the move

 @example
 ```ts
 refuseLinesNamingAFolderTheMoveTookAway({ lines, stoodOn, placements, removed, oldSourceText, oldPath: 'src/native/parent_folder', levelTake: false, sourceRoot: 'native' });
 ```
 */
export function refuseLinesNamingAFolderTheMoveTookAway({
  lines,
  stoodOn,
  placements,
  removed,
  oldSourceText,
  oldPath,
  levelTake,
  sourceRoot,
}: {
  readonly lines: readonly string[];
  readonly stoodOn: ReadonlyMap<string, string>;
  readonly placements: readonly FilePlacement[];
  readonly removed: readonly string[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly oldPath: string;
  readonly levelTake: boolean;
  readonly sourceRoot: string;
},): void {
  /**
   The files this move carries to another path or removes, each by the path it stands at now.
   */
  const carried: ReadonlySet<string> = new Set([
    ...placements.filter(function anotherPath(placement): boolean {
      return placement.source !== placement.target;
    },)
      .map(function underCrate(placement): string {
        return `src/${placement.source}`;
      },),
    ...removed,
  ],);
  /**
   Every path a file of the crate stands at after the move: a placed file at its target, and every other file where the
   move leaves it.
   */
  const standing: readonly string[] = [
    ...[...oldSourceText.keys(),].filter(function keepsItsPath(path): boolean {
      return !carried.has(path,);
    },)
      .map(function afterTheMove(path): string {
        return levelTake ? withoutLevel({
          path,
          sourceRoot,
        },) : path;
      },),
    ...placements.map(function atItsTarget(placement): string {
      return `src/${placement.target}`;
    },),
  ];
  for (const line of lines) {
    /**
     A `group-file` line records a file a group folder may not hold, and the branch that reads it keeps the line while the
     file stays, so its group word is left as that branch writes it.
     */
    if (line.startsWith('group-file ',)) continue;
    for (const word of line.split(' ',)) {
      if ((word !== oldPath) && (!word.startsWith(`${oldPath}/`,))) continue;
      /**
       A link's own path, and a file's, are written by the line's own branch: what no branch rewrote is a folder.
       */
      const segments: readonly string[] = word.split('/',);
      if (segments.includes('uses',)) continue;
      if (segments.at(-1,)
        ?.includes('.',)
        === true) continue;
      if (standing.some(function underIt(path): boolean {
        return path.startsWith(`${word}/`,);
      },)) continue;
      throw new SourceFolderMoveRefusalError(
        anAllowListLineTheMoveCannotWrite({
          line: stoodOn.get(line,) ?? line,
          word,
        }),
      );
    }
  }
}

/**
 One list's `uses` and `missing-link` lines, read against the folder graph the move leaves.

 A `uses` line tolerates a use only inside a loop, and a `missing-link` line records a pair whose use holds no link. A
 split makes uses between target folders visible and leaves others where they were, so every line about a pair with a
 target folder at either end is read again: one whose pair holds no use, or a `uses` line whose pair is in no loop, is
 dead and is dropped; and a pair with a use and no `uses` line, or no link, gains the line it needs.

 @param lines - the list's lines after the move

 @param graph - the folder graph the move leaves

 @param targetPaths - the target folders' paths

 @param linkPaths - the links that stand after the move

 @returns the lines the list keeps, each line the reconciliation adds with its proof, and each line it drops

 @example
 ```ts
 reconcileUseLines({ lines, graph, targetPaths, linkPaths });
 ```
 */
export function reconcileUseLines({
  lines,
  graph,
  targetPaths,
  linkPaths,
}: {
  readonly lines: readonly string[];
  readonly graph: ReturnType<typeof postMoveFolderGraph>;
  readonly targetPaths: ReadonlySet<string>;
  readonly linkPaths: ReadonlySet<string>;
}): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[];
  readonly deleted: readonly string[]
} {
  /**
   Whether a link stands at one folder's `uses/` entry after the move.

   @param from - the folder the link stands in

   @param to - the folder the link points at

   @returns whether the tree holds a link for that pair
   */
  function linked({
    from,
    to
  }: {
    readonly from: string;
    readonly to: string
  }): boolean {
    return linkPaths.has(`${from}/uses/${lastSegment({ path: to, },)}`,);
  }
  /**
   The lines the list keeps, the lines dropped, and the lines added with their proofs.
   */
  const kept: string[] = [];
  /**
   The lines the reconciliation drops, which name a pair the tree no longer holds a use for.
   */
  const dropped: string[] = [];
  /**
   The lines the reconciliation adds, each with the proof its pair gives.
   */
  const added: AddedAllowLine[] = [];
  /**
   The `uses` and `missing-link` lines the list holds after the reconciliation, so a pair takes one line of each kind.
   */
  const holds = new Set<string>();
  for (const line of lines) {
    /**
     The line's words, and the two folder ends a `uses` or a `missing-link` line carries.
     */
    const words: readonly string[] = line.split(' ',);
    /**
     Whether the line carries the two folder ends a `uses` or a `missing-link` line writes.
     */
    const twoEnded: boolean = ((words[0] === 'uses') || (words[0] === 'missing-link'))
      && (words.length > WORDS_OF_A_TWO_ENDED_LINE)
      && (words[2] === '->');
    if (!twoEnded) {
      kept.push(line,);
      continue;
    }
    /**
     The folders the line's two ends name, each as a path under `src/`.
     */
    const from: string = wordOf({
      words,
      position: 1,
    },);
    /**
     The folder the line's last end names, as a path under `src/`.
     */
    const to: string = wordOf({
      words,
      position: THIRD_WORD,
    },);
    if (from === to) {
      dropped.push(line,);
      continue;
    }
    /**
     Whether the line is about a pair this move can speak of: one whose use a target folder is at either end of.
     */
    const involved: boolean = targetPaths.has(from,) || targetPaths.has(to,);
    if (!involved) {
      kept.push(line,);
      holds.add(line,);
      continue;
    }
    /**
     Whether the pair holds a use after the move, and whether that use is inside a loop.
     */
    const used: boolean = graph.edges
      .get(from,)
      ?.has(to,)
      === true;
    /**
     Whether the pair's use stands inside a loop, which a `uses` line tolerates.
     */
    const looped: boolean = used && reachesBack({
      edges: graph.edges,
      from,
      to,
    },);
    /**
     Whether a `uses/` link answers the pair, which is what a `missing-link` line may not be written for.
     */
    const hasLink: boolean = linked({
      from,
      to,
    },);
    if (words[0] === 'uses') {
      if (!looped) {
        dropped.push(line,);
        continue;
      }
      kept.push(line,);
      holds.add(line,);
      continue;
    }
    if ((!used) || hasLink) {
      dropped.push(line,);
      continue;
    }
    kept.push(line,);
    holds.add(line,);
  }
  /**
   Every pair the split speaks of, which gains the line its use needs.
   */
  const pairs: readonly (readonly [
    string,
    string
  ])[] = [...graph.edges,].flatMap(function ofOne(
    edge: readonly [
      string,
      ReadonlySet<string>
    ]
  ): readonly (readonly [
    string,
    string
  ])[] {
    /**
     The folder an edge stands at and the folders it reaches.
     */
    const [from, targets,] = edge;
    return [...targets,].map(function pair(to): readonly [
      string,
      string
    ] {
      return [
        from,
        to,
      ];
    },);
  },);
  for (const [from, to] of pairs) {
    if (from === to) continue;
    if ((!targetPaths.has(from,)) && (!targetPaths.has(to,))) continue;
    /**
     Whether the pair's use is inside a loop, and whether a link answers it.
     */
    const looped: boolean = reachesBack({
      edges: graph.edges,
      from,
      to,
    },);
    /**
     Whether a `uses/` link answers the pair, which is what a `missing-link` line may not be written for.
     */
    const hasLink: boolean = linked({
      from,
      to,
    },);
    /**
     The proof of both lines: the file that makes the use, and the moved file it named.
     */
    const using: string = graph.userOf
      .get(`${from} -> ${to}`,)
      ?? '';
    /**
     The moved file the use named, and the file that makes the use where none was named.
     */
    const named: string = graph.movedOf
      .get(`${from} -> ${to}`,)
      ?? using;
    if (using === '') continue;
    if (looped) {
      /**
       The line the loop's edge needs, which the list may already hold.
       */
      const line = `uses ${from} -> ${to}`;
      if (!holds.has(line,)) {
        holds.add(line,);
        kept.push(line,);
        added.push({
          line,
          usedBy: [using,],
          stoodBefore: [named,],
        },);
      }
    }
    if (hasLink) continue;
    /**
     The line the pair's missing link needs, which the list may already hold.
     */
    const line = `missing-link ${from} -> ${to}`;
    if (holds.has(line,)) continue;
    holds.add(line,);
    kept.push(line,);
    added.push({
      line,
      usedBy: [using,],
      stoodBefore: [named,],
    },);
  }
  return {
    lines: kept,
    added,
    deleted: dropped,
  };
}
