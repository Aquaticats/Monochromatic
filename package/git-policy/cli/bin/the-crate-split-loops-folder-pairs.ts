/**
 What ends a pair of target folders that use each other: the fewest files whose move leaves no use running one way, and
 the uses of each direction once those files have moved.

 A pair is ended when no use runs from one of its folders into the other in one of the two directions, which is what a
 placement row buys: a moved file keeps its uses of the files it leaves behind, so the cut is given every use whose two
 ends are files of the pair and not only the uses that run between the two folders.

 @module
 */

import { fewestFilesToMove, } from './the-crate-split-loops-folders-cut.ts';
import { usesBetween, } from './the-crate-split-loops-folders.ts';
import type { Graph, } from './the-crate-split-loops-graph-sets.ts';
import { mutualPairsOf, } from './the-crate-split-loops-graphs.ts';
import type { FolderPair, } from './the-crate-split-loops-reading-shapes.ts';
import type { Use, } from './the-crate-split-loops-uses.ts';

/**
 The uses of each direction once a set of files has moved from one folder of a pair to the other.

 A moved file stands on the other folder's side, and a file that stays stands on its own folder's side, so a use between
 two files of the pair is a use of the first folder by the second when its writing file stands on the second folder's side
 and the file it names stands on the first's, and a use of the second by the first the other way round.

 @param uses - every use whose two ends are files of the pair

 @param first - the files of the pair's first folder

 @param second - the files of the pair's second folder

 @param moved - the files that move to the other folder of the pair

 @returns the uses of each direction once those files have moved

 @example
 ```ts
 const after = usesAfterTheMove({ uses: amongThePair, first, second, moved: ['a/one.rs'] });
 ```
 */
export function usesAfterTheMove({
  uses,
  first,
  second,
  moved,
}: {
  readonly uses: readonly Use[];
  readonly first: readonly string[];
  readonly second: readonly string[];
  readonly moved: readonly string[];
},): {
  readonly firstToSecond: number;
  readonly secondToFirst: number
} {
  /* The IIFE keeps the two counts out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function countedAfterTheMove(): {
    readonly firstToSecond: number;
    readonly secondToFirst: number
  } {
    /**
     The side of the pair each file stands on once the named files have moved, `true` for the first folder's.
     */
    const onTheFirstSide = new Map<string, boolean>();
    for (const file of first) onTheFirstSide.set(
      file,
      !moved.includes(file,),
    );
    for (const file of second) onTheFirstSide.set(
      file,
      moved.includes(file,),
    );
    /**
     The uses of each direction.
     */
    const counted = {
      firstToSecond: 0,
      secondToFirst: 0,
    };
    for (const use of uses) {
      /**
       The side the use's writing file stands on once the named files have moved.
       */
      const from = onTheFirstSide.get(use.from,);
      /**
       The side the file the use names stands on once the named files have moved.
       */
      const to = onTheFirstSide.get(use.to,);
      if ((from === true) && (to === false))
        counted.firstToSecond += 1;
      if ((from === false) && (to === true))
        counted.secondToFirst += 1;
    }
    return counted;
  })();
}

/**
 The fewest files whose move ends a pair of folders that use each other, whichever of the two directions it empties.

 A pair is ended when no use runs one way, and which way a cut empties depends on which folder it reads as the first: the
 cut forbids a use running from the second folder's side into the first's, so the two orientations are two different
 problems and the answer is the smaller of them. A tie keeps the orientation whose folders are in code unit order.

 @param first - the files of the pair's first folder, in code unit order

 @param second - the files of the pair's second folder, in code unit order

 @param uses - every use whose two ends are files of the pair

 @returns the files to move, each to the other folder of the pair

 @example
 ```ts
 const moved = fewestFilesThatEndThePair({ first, second, uses: amongThePair });
 ```
 */
export function fewestFilesThatEndThePair({
  first,
  second,
  uses,
}: {
  readonly first: readonly string[];
  readonly second: readonly string[];
  readonly uses: readonly Use[];
},): readonly string[] {
  /**
   The cut that empties the uses running from the second folder into the first.
   */
  const forwards = fewestFilesToMove({
    first,
    second,
    uses,
  },);
  /**
   The cut that empties the uses running from the first folder into the second.
   */
  const backwards = fewestFilesToMove({
    first: second,
    second: first,
    uses,
  },);
  if (!forwards.found)
    return backwards.moved;
  if (!backwards.found)
    return forwards.moved;
  return backwards.moved
    .length
    < forwards.moved
      .length ? backwards.moved : forwards.moved;
}

/**
 The pairs of target folders that use each other, each with the uses of both directions and the word that ends it.

 A pair whose files share a loop between files reads `CODE`, because no move of a file of that loop ends it; every other
 pair reads `ROW`, with the fewest files whose move to the other folder leaves no use running both ways.

 @param graph - the folder graph

 @param uses - the uses that count

 @param releaseFiles - the files the release build compiles

 @param folderOfFile - the folder each placed file stands in

 @param loopOfFile - the loop between files each file stands in

 @returns the pairs, the ones a change of code ends first

 @example
 ```ts
 const pairs = pairsOf({ graph, uses, releaseFiles, folderOfFile, loopOfFile });
 ```
 */
export function pairsOf({
  graph,
  uses,
  releaseFiles,
  folderOfFile,
  loopOfFile,
}: {
  readonly graph: Graph;
  readonly uses: readonly Use[];
  readonly releaseFiles: readonly string[];
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly loopOfFile: ReadonlyMap<string, readonly string[]>;
},): readonly FolderPair[] {
  return mutualPairsOf({ graph, },)
    .map(function ended(pair) {
      /**
       The uses of each direction.
       */
      const both = usesBetween({
        uses,
        folderOfFile,
        pair,
      },);
      /**
       The files of the pair, each folder's own.
       */
      const first = releaseFiles.filter(function inFirst(file) {
        return folderOfFile.get(file,) === pair[0];
      },);
      /**
       The files of the pair's second folder.
       */
      const second = releaseFiles.filter(function inSecond(file) {
        return folderOfFile.get(file,) === pair[1];
      },);
      /**
       The loop between files that holds two of the pair's files, when one does.
       */
      const shared = [...new Set([
        ...first,
        ...second,
      ].map(function loopName(file) {
        return (loopOfFile.get(file,)
          ?? []).join('\u0000',);
      },)),]
        .filter(function named(name) {
          return name !== '';
        },)
        .map(function members(name) {
          return name.split('\u0000',);
        },)
        .find(function twoOfThem(loop: readonly string[],) {
          return [
            ...first,
            ...second,
          ].filter(function member(file) {
            return loop.includes(file,);
          },)
            .length
            > 1;
        },);
      if (shared !== undefined) {
        return {
          first: pair[0],
          second: pair[1],
          ends: 'CODE' as const,
          why: 'a loop between files' as const,
          moved: [],
          fileLoop: shared,
          afterTheMove: {
            firstToSecond: both.firstToSecond
              .length,
            secondToFirst: both.secondToFirst
              .length,
          },
          ...both,
        };
      }
      /**
       Every use whose two ends are files of the pair: the two directions between the folders, and the uses among the
       files of each folder's own. A moved file keeps its uses of the files it leaves behind, so a cut given only the two
       directions would name a set whose move leaves a use running back the other way.
       */
      const amongThePair = uses.filter(function inside(use) {
        return (first.includes(use.from,) && (first.includes(use.to,) || second.includes(use.to,)))
          || (second.includes(use.from,) && (second.includes(use.to,) || first.includes(use.to,)));
      },);
      /**
       The fewest files whose move ends the pair, whichever of the two directions it empties.
       */
      const moved = fewestFilesThatEndThePair({
        first,
        second,
        uses: amongThePair,
      },);
      /**
       Whether the only ending move is a whole folder's, which is no placement row: a row moves some files and leaves a
       file of each folder where it stands. The fewest files is then a folder's whole count, and no smaller set stands.
       */
      const coversAFolder = ((first.length > 0) && first.every(function movedOne(file) {
        return moved.includes(file,);
      },)) || second.every(function movedOne(file) {
        return moved.includes(file,);
      },);
      if (coversAFolder) {
        return {
          first: pair[0],
          second: pair[1],
          ends: 'CODE' as const,
          why: 'every file of one folder' as const,
          moved: [],
          fileLoop: [],
          afterTheMove: {
            firstToSecond: both.firstToSecond
              .length,
            secondToFirst: both.secondToFirst
              .length,
          },
          ...both,
        };
      }
      return {
        first: pair[0],
        second: pair[1],
        ends: 'ROW' as const,
        why: '' as const,
        moved,
        fileLoop: [],
        afterTheMove: usesAfterTheMove({
          uses: amongThePair,
          first,
          second,
          moved,
        },),
        ...both,
      };
    },)
    .toSorted(function codeFirst(
      one: FolderPair,
      other: FolderPair,
    ) {
      if (one.ends !== other.ends)
        return one.ends === 'CODE' ? -1 : 1;
      if ((one.ends === 'ROW') && (one.moved
        .length
        !== other.moved
          .length))
        return one.moved
          .length
          - other.moved
            .length;
      if ((one.ends === 'CODE') && (one.fileLoop
        .length
        !== other.fileLoop
          .length))
        return other.fileLoop
          .length
          - one.fileLoop
            .length;
      /**
       The two folders, which break a tie of two equal pairs.
       */
      return `${one.first}\u0000${one.second}`.localeCompare(`${other.first}\u0000${other.second}`,);
    },);
}
